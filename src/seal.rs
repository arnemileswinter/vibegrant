//! Encrypting a credential to the agent's public key, so plain `openssl cms -decrypt` opens it.

use std::sync::OnceLock;

use anyhow::{Context, Result, bail};
use openssl::{
    asn1::Asn1Time,
    cms::{CMSOptions, CmsContentInfo},
    hash::MessageDigest,
    pkey::{PKey, Private, Public},
    rsa::Rsa,
    stack::Stack,
    symm::Cipher,
    x509::{X509, X509NameBuilder},
};

use crate::model::sha256_hex;

pub const MIN_RSA_BITS: u32 = 3072;
pub const MAX_RSA_BITS: u32 = 8192;
/// An 8192-bit key is about 1.2 kB of PEM; anything much longer is not a key.
pub const MAX_PEM_BYTES: usize = 16 * 1024;

/// Parses an agent's PEM public key; RSA of 3072 to 8192 bits.
pub fn parse_public_key(pem: &str) -> Result<PKey<Public>> {
    if pem.len() > MAX_PEM_BYTES {
        bail!("public_key is too long");
    }
    let key = PKey::public_key_from_pem(pem.as_bytes()).context("public_key is not a PEM public key")?;
    let rsa = key.rsa().context("public_key must be an RSA key")?;
    if rsa.size() * 8 < MIN_RSA_BITS {
        bail!("public_key must have at least {MIN_RSA_BITS} bits");
    }
    if rsa.size() * 8 > MAX_RSA_BITS {
        bail!("public_key must have at most {MAX_RSA_BITS} bits");
    }
    Ok(key)
}

/// The key as PEM again: what is stored is the key that was parsed, without anything else the sender put
/// around it.
pub fn public_key_pem(key: &PKey<Public>) -> Result<String> {
    Ok(String::from_utf8(key.public_key_to_pem()?)?)
}

/// SHA-256 over the key's DER, as `openssl pkey -pubin -outform DER | sha256sum` prints it.
pub fn fingerprint(key: &PKey<Public>) -> Result<String> {
    Ok(sha256_hex(&key.public_key_to_der()?))
}

/// CMS EnvelopedData (PEM) for the key. CMS needs a recipient certificate; a throwaway one carries the
/// agent's key and is signed by a throwaway key, which `cms -decrypt -inkey` does not check.
pub fn seal(key: &PKey<Public>, plaintext: &[u8]) -> Result<String> {
    let signer = signer()?;
    let mut name = X509NameBuilder::new()?;
    name.append_entry_by_text("CN", "vibegrant agent")?;
    let name = name.build();
    let mut b = X509::builder()?;
    b.set_version(2)?;
    b.set_subject_name(&name)?;
    b.set_issuer_name(&name)?;
    b.set_pubkey(key)?;
    b.set_not_before(Asn1Time::days_from_now(0)?.as_ref())?;
    b.set_not_after(Asn1Time::days_from_now(1)?.as_ref())?;
    b.sign(signer, MessageDigest::sha256())?;
    let mut certs = Stack::new()?;
    certs.push(b.build())?;
    let cms = CmsContentInfo::encrypt(&certs, plaintext, Cipher::aes_256_cbc(), CMSOptions::BINARY)?;
    Ok(String::from_utf8(cms.to_pem()?)?)
}

/// The throwaway signer, made once: generating an RSA key takes long enough on a small node that it should
/// not happen inside every approval.
pub fn signer() -> Result<&'static PKey<Private>> {
    static SIGNER: OnceLock<PKey<Private>> = OnceLock::new();
    if let Some(k) = SIGNER.get() {
        return Ok(k);
    }
    let k = PKey::from_rsa(Rsa::generate(2048)?)?;
    Ok(SIGNER.get_or_init(|| k))
}

/// A kubeconfig that reaches the cluster through vibegrant's proxy.
pub fn kubeconfig(server: &str, cluster: &str, namespace: &str, token: &str) -> String {
    let ns = if namespace.is_empty() { "default" } else { namespace };
    format!(
        "apiVersion: v1\nkind: Config\nclusters:\n- name: {cluster}\n  cluster:\n    server: {server}\n\
         users:\n- name: vibegrant\n  user:\n    token: {token}\n\
         contexts:\n- name: {cluster}\n  context:\n    cluster: {cluster}\n    user: vibegrant\n    namespace: {ns}\n\
         current-context: {cluster}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent_key(bits: u32) -> (PKey<Private>, String) {
        let k = PKey::from_rsa(Rsa::generate(bits).unwrap()).unwrap();
        let pem = String::from_utf8(k.public_key_to_pem().unwrap()).unwrap();
        (k, pem)
    }

    #[test]
    fn sealed_opens_with_the_agent_key_only() {
        let (key, pem) = agent_key(3072);
        let public = parse_public_key(&pem).unwrap();
        let sealed = seal(&public, b"secret kubeconfig").unwrap();
        assert!(sealed.starts_with("-----BEGIN CMS-----"));

        let cms = CmsContentInfo::from_pem(sealed.as_bytes()).unwrap();
        let out = cms.decrypt_without_cert_check(&key).unwrap();
        assert_eq!(out, b"secret kubeconfig");

        let (other, _) = agent_key(3072);
        let cms = CmsContentInfo::from_pem(sealed.as_bytes()).unwrap();
        assert!(cms.decrypt_without_cert_check(&other).is_err());
    }

    #[test]
    fn refuses_small_and_non_rsa_keys() {
        let (_, small) = agent_key(2048);
        assert!(parse_public_key(&small).is_err());
        let ec = openssl::ec::EcKey::generate(
            &openssl::ec::EcGroup::from_curve_name(openssl::nid::Nid::X9_62_PRIME256V1).unwrap(),
        )
        .unwrap();
        let ec_pem = String::from_utf8(PKey::from_ec_key(ec).unwrap().public_key_to_pem().unwrap()).unwrap();
        assert!(parse_public_key(&ec_pem).is_err());
        assert!(parse_public_key("not a key").is_err());
    }

    /// F-20: an oversized key or text is refused, and what is stored is only the key.
    #[test]
    fn refuses_oversized_keys_and_normalises() {
        let (_, pem) = agent_key(3072);
        let padded = format!("{pem}{}", "x".repeat(MAX_PEM_BYTES));
        assert!(parse_public_key(&padded).is_err());
        let with_extra = format!("{pem}anything after the key\n");
        let key = parse_public_key(&with_extra).unwrap();
        assert_eq!(public_key_pem(&key).unwrap(), pem);
    }

    #[test]
    fn kubeconfig_names_the_proxy() {
        let k = kubeconfig("https://g.example/k8s/abc", "prod", "", "tok");
        assert!(k.contains("server: https://g.example/k8s/abc"));
        assert!(k.contains("token: tok"));
        assert!(k.contains("namespace: default"));
    }

    /// What the agent instructions tell agents to run: plain `openssl` on the command line.
    #[test]
    fn opens_with_the_openssl_cli() {
        let Ok(bin) = which_openssl() else { return };
        let dir = std::env::temp_dir().join(format!("vibegrant-seal-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (key, pem) = agent_key(3072);
        std::fs::write(dir.join("vibegrant.key"), key.private_key_to_pem_pkcs8().unwrap()).unwrap();
        let sealed = seal(&parse_public_key(&pem).unwrap(), b"apiVersion: v1\n").unwrap();
        std::fs::write(dir.join("kubeconfig.cms"), sealed).unwrap();
        let st = std::process::Command::new(bin)
            .current_dir(&dir)
            .args([
                "cms",
                "-decrypt",
                "-inform",
                "PEM",
                "-in",
                "kubeconfig.cms",
                "-inkey",
                "vibegrant.key",
                "-out",
                "kubeconfig",
            ])
            .status()
            .unwrap();
        assert!(st.success());
        assert_eq!(std::fs::read(dir.join("kubeconfig")).unwrap(), b"apiVersion: v1\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn which_openssl() -> Result<std::path::PathBuf, ()> {
        std::env::var_os("PATH")
            .and_then(|p| {
                std::env::split_paths(&p)
                    .map(|d| d.join("openssl"))
                    .find(|f| f.is_file())
            })
            .ok_or(())
    }
}
