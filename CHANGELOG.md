# Changelog

## [0.5.0](https://github.com/arnemileswinter/vibegrant/compare/v0.4.0...v0.5.0) (2026-12-29)


### Features

* the approval shows the start of the agent's key, and the agent is told to show it ([1cc0f2a](https://github.com/arnemileswinter/vibegrant/commit/1cc0f2a5bfe24653b272eab64081b4a62473c1e5))


### Bug Fixes

* leases outlive a restart, engine resets and connections are bounded ([9de1b57](https://github.com/arnemileswinter/vibegrant/commit/9de1b57cc42e4a4d1f60d685303bda3ae4dd0781))
* security hardening after a review of 0.4.0 ([#15](https://github.com/arnemileswinter/vibegrant/issues/15)) ([4801882](https://github.com/arnemileswinter/vibegrant/commit/480188209b373d3a596175f2280fc7dc9a3e30bb))
* sign-in starts, session cookie, agent keys, proxy headers, notification text, stalled bodies ([a71caff](https://github.com/arnemileswinter/vibegrant/commit/a71caff28acf480e35477ee8021e4277ef42a54e))
* what an independent review of this branch found ([db413bd](https://github.com/arnemileswinter/vibegrant/commit/db413bdf80da472e0fcce514bb7b1c5294b3851f))

## [0.4.0](https://github.com/arnemileswinter/vibegrant/compare/v0.3.0...v0.4.0) (2026-12-29)


### Features

* an ended grant says so, kubectl --raw paths, metrics and health for operators ([#13](https://github.com/arnemileswinter/vibegrant/issues/13)) ([56ec4b2](https://github.com/arnemileswinter/vibegrant/commit/56ec4b2128c8ace21dfcac9652274543d970202b))
* metrics and health answers on a listener of their own ([817a0c3](https://github.com/arnemileswinter/vibegrant/commit/817a0c359715545d7d48267ea8c3a69a0e19f20f))
* tell the holder of an ended grant's token that the grant has ended ([218ba17](https://github.com/arnemileswinter/vibegrant/commit/218ba1735f1a60614d5dad00c19a3f57d5bcbd3e))

## [0.3.0](https://github.com/arnemileswinter/vibegrant/compare/v0.2.0...v0.3.0) (2026-12-29)


### Features

* **app:** clearer approver app: signs with words, no risk level, no yellow; the bare address leads to the app ([51dd91c](https://github.com/arnemileswinter/vibegrant/commit/51dd91cc20fc4474db3603342d1544910bafba38))
* **app:** every sign with its word, and the fixes from five test users and a design review ([5512c45](https://github.com/arnemileswinter/vibegrant/commit/5512c459d9ea59875ee5cac48667814815c0869e))
* **app:** no risk level of the app's own: the marks are the risk signs ([a53e10f](https://github.com/arnemileswinter/vibegrant/commit/a53e10f6f36c872e49f499e5ecb4f0c09181526a))
* **app:** no yellow: high risk is the red of 'stop', thinned ([a4030e5](https://github.com/arnemileswinter/vibegrant/commit/a4030e52726b03ed3e3ddbdc60fffc37c3b44281))
* **app:** one grammar along the journey: grouping, alignment and signs that mean one thing ([1ebd822](https://github.com/arnemileswinter/vibegrant/commit/1ebd822d6ab76ee7fb7d51ee48d960e1634b8849))
* **app:** plain words on the risk signs, one card for 'New link' and what it makes ([8ce8b98](https://github.com/arnemileswinter/vibegrant/commit/8ce8b9843f5f7f350d8c9055123bb3723487e763))
* **app:** say what you lose with notifications off, name your own place among the approvers ([a8a9842](https://github.com/arnemileswinter/vibegrant/commit/a8a98429e5f66745a6d0b53a0789f66ff0f25b69))
* keep what the agent asked for, when a request was denied and who closed a link ([5812cd6](https://github.com/arnemileswinter/vibegrant/commit/5812cd66fe86b27afd6f71690f7a487105b1b1c9))
* the bare address of the app leads to the app ([dd239ee](https://github.com/arnemileswinter/vibegrant/commit/dd239eed24f00eeac20f9329d3746b1a8f73ddfc))
* with VG_BAO_ENGINE_RESET, have OpenBao's Kubernetes engine read its credential again ([819d506](https://github.com/arnemileswinter/vibegrant/commit/819d5062003d44de4f2402ad5dbf7ed8ab23aafa))


### Bug Fixes

* a mint that OpenBao does not answer in time is reported as that ([819d506](https://github.com/arnemileswinter/vibegrant/commit/819d5062003d44de4f2402ad5dbf7ed8ab23aafa))
* a mint to a path without a Kubernetes engine is not reported as storage being down ([819d506](https://github.com/arnemileswinter/vibegrant/commit/819d5062003d44de4f2402ad5dbf7ed8ab23aafa))
* after a lease that cannot be revoked, leave the other stuck leases to the next sweep ([819d506](https://github.com/arnemileswinter/vibegrant/commit/819d5062003d44de4f2402ad5dbf7ed8ab23aafa))
* remember only a refused credential of the engine, and say when it was last seen ([819d506](https://github.com/arnemileswinter/vibegrant/commit/819d5062003d44de4f2402ad5dbf7ed8ab23aafa))
* revoke the lease of a grant that ended by its time ([3874af2](https://github.com/arnemileswinter/vibegrant/commit/3874af2f6b23da34a09e92a916856a8ddc35e033))
* say when OpenBao answered but did not create the access ([6161b24](https://github.com/arnemileswinter/vibegrant/commit/6161b24391be9309b9b264c92e0f6183b7f11312))
* say when OpenBao did not create the access, and let vibegrant repair a refused engine credential ([#12](https://github.com/arnemileswinter/vibegrant/issues/12)) ([0ceef02](https://github.com/arnemileswinter/vibegrant/commit/0ceef0265bd2fc9095c56398d0e7a6d9878966a4))

## [0.2.0](https://github.com/arnemileswinter/vibegrant/compare/v0.1.1...v0.2.0) (2026-12-29)


### Features

* new approver app (TypeScript + Preact), one-press journey, serve under any path ([11f3f7c](https://github.com/arnemileswinter/vibegrant/commit/11f3f7cea3883af1a6df4fa7d6ff50890955317a))
* new approver app in TypeScript and Preact; serve under any public path ([8e1fbc5](https://github.com/arnemileswinter/vibegrant/commit/8e1fbc5e43b0bf9b70e0f72a73f3da25f00b5530))


### Bug Fixes

* per-name sign-in limit, trusted proxies, connection limits; more tests ([eb64a6b](https://github.com/arnemileswinter/vibegrant/commit/eb64a6be2bab2d878557dc0e9911436208f262ca))
* per-name sign-in limit, trusted proxies, connection limits; more tests ([cd5be62](https://github.com/arnemileswinter/vibegrant/commit/cd5be62dc8333fed6a104defc8b5c00a0187eb54))

## [0.1.1](https://github.com/arnemileswinter/vibegrant/compare/v0.1.0...v0.1.1) (2026-12-28)


### Bug Fixes

* validate identifiers, harden approvals, revocation and the proxy ([383e87b](https://github.com/arnemileswinter/vibegrant/commit/383e87b01655c403ff917651680e2693f93cfeb9))
* validate identifiers, harden approvals, revocation and the proxy (security review) ([#3](https://github.com/arnemileswinter/vibegrant/issues/3)) ([0d5be44](https://github.com/arnemileswinter/vibegrant/commit/0d5be445bc6ec4728249a35c1b4db893d795e1d1))

## 0.1.0 (2026-12-28)


### Features

* vibegrant, human-approved Kubernetes access for agents ([9391fae](https://github.com/arnemileswinter/vibegrant/commit/9391fae57b65de00dd96afa80f20097778169792))
