"use strict";
(() => {
  // node_modules/preact/dist/preact.mjs
  var n;
  var t;
  var r;
  var i;
  var f;
  var u;
  var o;
  var e;
  var l;
  var c;
  var a;
  var s;
  var h = /* @__PURE__ */ Symbol.for("pv");
  var p = {};
  var y = [];
  var v = /^m(i|n|o|s|text|space)$/;
  var w = Array.isArray;
  var d = y.slice;
  var _ = Object.assign;
  function g(n2) {
    n2 && n2.parentNode && n2.remove();
  }
  function m(r3, i3, f4, u3, o4) {
    var e3 = { type: r3, props: i3, key: f4, ref: u3, __k: null, __: null, __b: 0, __e: null, __c: null, constructor: h, __v: o4 || ++t, __i: -1, __u: 0 };
    return !o4 && n.vnode && n.vnode(e3), e3;
  }
  function $(n2) {
    return n2.children;
  }
  function x(n2, t3) {
    this.props = n2, this.context = t3, this.__g = 0;
  }
  function S(n2, t3) {
    if (null != t3) {
      for (var r3; t3 < n2.__k.length; t3++) if ((r3 = n2.__k[t3]) && r3.__e) return r3.__e;
      if ("function" != typeof n2.type || n2.props.__P) return null;
    }
    return n2.__ && S(n2.__, n2.__i + 1);
  }
  function C(t3) {
    (8 & t3.__g || (t3.__g |= 8, i.push(t3), u++)) && f == n.debounceRendering || ((f = n.debounceRendering) || queueMicrotask)(j);
  }
  function j() {
    try {
      for (var t3, r3, e3, l3, c3, a4, s3, p3 = 1; i.length; ) if (n.__k && n.__k(), i.length > p3 && i.sort(o), t3 = i.shift(), p3 = i.length, t3 && 8 & t3.__g && (c3 = t3.__P) && (l3 = (r3 = t3.__v).__e, a4 = [], s3 = [], (e3 = _({ constructor: h }, r3)).__v = r3.__v + 1, n.vnode && n.vnode(e3), N(c3, e3, r3, t3.__n, c3.namespaceURI, 32 & r3.__u ? [l3] : null, a4, l3 || S(r3), 32 & r3.__u, s3), e3.__v = r3.__v, e3.__.__k[e3.__i] = e3, B(a4, e3, s3), r3.__ = r3.__e = null, e3.__e != l3)) for (; (e3 = e3.__) && e3.__c && !e3.props.__P; ) e3.__e = null, e3.__k.some(function(n2) {
        return n2 && (e3.__e = n2.__e);
      });
    } finally {
      (u = i.length) && (f || queueMicrotask)(j);
    }
  }
  function L(n2, t3, r3, i3, f4, u3, o4, e3, l3, c3, a4) {
    var s3, h3, v3, d3, _3, g3, k2, b = i3.__k || y;
    for (w(t3) || (t3 = [t3]), l3 = H(r3, t3, b, l3, g3 = t3.length), s3 = 0; s3 < g3; s3++) null != (v3 = r3.__k[s3]) && (h3 = ~v3.__i && b[v3.__i] || p, v3.__i = s3, k2 = N(n2, v3, h3, f4, u3, o4, e3, l3, c3, a4), d3 = v3.__e, (h3.ref != v3.ref || 8 & h3.__u) && (h3.ref && E(h3.ref, null, v3, h3), v3.ref && a4.push(v3.ref, v3.__c || d3, v3)), _3 = _3 || d3, !(4 & v3.__u) || v3.__v && l3 && l3 == h3.__e && "function" == typeof v3.type ? "function" == typeof v3.type && void 0 !== k2 ? l3 = k2 : d3 && (l3 = d3.nextSibling) : l3 = I(v3, l3, n2, !h3.__v), h3.__ && (h3.__ = h3.__e = null), v3.__u &= -21);
    return r3.__e = _3, l3;
  }
  function H(n2, t3, r3, i3, f4) {
    var u3, o4, e3, l3, c3, a4, s3, p3, y3, v3 = r3.length, d3 = v3, _3 = 0, g3 = 0, k2 = n2.__k = Array(f4);
    for (u3 = 0; u3 < f4; u3++) null != (o4 = t3[u3]) && "boolean" != typeof o4 && "function" != typeof o4 ? ("object" != typeof o4 || o4.constructor === String ? o4 = k2[u3] = m(null, o4) : w(o4) ? o4 = k2[u3] = m($, { children: o4 }) : o4.constructor === h && o4.__b ? o4 = k2[u3] = m(o4.type, o4.props, o4.key, o4.ref, o4.__v) : k2[u3] = o4, l3 = u3 + _3, o4.__ = n2, o4.__b = n2.__b + 1, e3 = null, ~(c3 = o4.__i = A(o4, r3, l3, d3)) && (d3--, (e3 = r3[c3]) && (e3.__u |= 2)), e3 && e3.__v ? (o4.__u |= 16, c3 == l3 - 1 ? _3-- : c3 == l3 + 1 ? _3++ : c3 != l3 && (c3 > l3 ? _3-- : _3++, g3 = 1)) : (~c3 || (f4 > v3 ? _3-- : f4 < v3 && _3++), "function" != typeof o4.type && (o4.__u |= 4))) : k2[u3] = null;
    if (g3) {
      for (a4 = [], s3 = [], u3 = 0; u3 < f4; u3++) if ((o4 = k2[u3]) && 16 & o4.__u) {
        for (_3 = 0, p3 = a4.length; _3 < p3; ) a4[y3 = _3 + p3 >> 1] < o4.__i ? _3 = y3 + 1 : p3 = y3;
        a4[_3] = o4.__i, s3[u3] = _3 + 1;
      }
      for (_3 = a4.length; u3--; ) s3[u3] && (s3[u3] == _3 ? _3-- : k2[u3].__u |= 4);
    }
    if (d3) for (u3 = 0; u3 < v3; u3++) !(e3 = r3[u3]) || 2 & e3.__u || (e3.__e == i3 && (i3 = S(e3)), F(e3, e3));
    return i3;
  }
  function I(n2, t3, r3, i3) {
    var f4, u3, o4, e3, l3;
    if ("function" == typeof n2.type) {
      if (n2.props.__P) return t3;
      if (f4 = n2.__k) for (u3 = 0; u3 < f4.length; u3++) (o4 = f4[u3]) && (o4.__ = n2, t3 = I(o4, t3, r3, false));
      return t3;
    }
    for (t3 && !t3.parentNode && (t3 = S(n2)) && !t3.parentNode && (t3 = null), e3 = n2.__e, l3 = t3; l3 && 8 == l3.nodeType; ) l3 = l3.nextSibling;
    for (e3 != l3 && (!i3 && r3.moveBefore && e3.parentNode ? r3.moveBefore(e3, t3) : r3.insertBefore(e3, t3 || null)), t3 = e3; (t3 = t3 && t3.nextSibling) && 8 == t3.nodeType && !t3.data.startsWith("$s"); ) ;
    return t3;
  }
  function A(n2, t3, r3, i3) {
    var f4, u3 = n2.key, o4 = n2.type, e3 = t3[r3], l3 = e3 && !(2 & e3.__u);
    if (null === e3 && null == u3 || l3 && u3 == e3.key && o4 == e3.type) return r3;
    if (i3 > (l3 ? 1 : 0)) {
      for (f4 = r3 - 1; f4 >= 0; f4--) if ((e3 = t3[f4]) && !(2 & e3.__u) && u3 == e3.key && o4 == e3.type) return f4;
      for (f4 = r3 + 1; f4 < t3.length; f4++) if ((e3 = t3[f4]) && !(2 & e3.__u) && u3 == e3.key && o4 == e3.type) return f4;
    }
    return -1;
  }
  function O(n2, t3, r3) {
    null == r3 && (r3 = ""), "-" == t3[0] ? n2.setProperty(t3, r3) : n2[t3] = r3;
  }
  function P(n2, t3, r3, i3, f4) {
    var u3, o4;
    if ("style" == t3) if ("string" == typeof r3) n2.style.cssText = r3;
    else {
      if ("string" == typeof i3 && (n2.style.cssText = i3 = ""), i3) for (t3 in i3) r3 && t3 in r3 || O(n2.style, t3);
      if (r3) for (t3 in r3) i3 && r3[t3] === i3[t3] || O(n2.style, t3, r3[t3]);
    }
    else if ("o" == t3[0] && "n" == t3[1]) "function" != typeof r3 && (r3 = null), (n2.__e || (n2.__e = {}))[t3] = r3, r3 && "function" == typeof i3 || (o4 = a[t3] || (a[t3] = T(t3)), (n2.__a || (n2.__a = {}))[t3] = c, u3 = t3 != (t3 = t3.replace(l, "$1")), (t3 = t3.slice(2))[0] < "a" && (t3 = t3.toLowerCase()), r3 ? n2.addEventListener(t3, o4, u3) : n2.removeEventListener(t3, o4, u3));
    else {
      if ("http://www.w3.org/2000/svg" == f4) t3 = t3.replace(/xlink(H|:h)/, "h").replace(/sName$/, "s");
      else if ("width" != t3 && "height" != t3 && "href" != t3 && "list" != t3 && "form" != t3 && "tabIndex" != t3 && "download" != t3 && "rowSpan" != t3 && "colSpan" != t3 && "role" != t3 && "popover" != t3 && t3 in n2) try {
        return void (n2[t3] = null == r3 ? "" : r3);
      } catch (n3) {
      }
      if ("function" == typeof r3) return;
      null == r3 || false === r3 && "-" != t3[4] ? n2.removeAttribute(t3) : n2.setAttribute(t3, "popover" == t3 && 1 == r3 ? "" : r3);
    }
  }
  function T(t3) {
    return function(r3) {
      var i3 = this.__e;
      if (i3) {
        if (i3 = i3[t3], null == r3[e]) r3[e] = c++;
        else if (r3[e] < this.__a[t3]) return;
        return i3(n.event ? n.event(r3) : r3);
      }
    };
  }
  function N(t3, r3, i3, f4, u3, o4, e3, l3, c3, a4) {
    var s3, p3, v3, w2, d3, k2, b, m3, M, C3, j2, H2, I2, q, A3, O4, P3, T2, N2 = r3.type;
    if (r3.constructor !== h) return null;
    128 & i3.__u && (c3 = 32 & i3.__u, s3 = i3.__c.__z) && (r3.__u |= c3, p3 = o4 = [], 8 == s3.nodeType ? l3 = V(s3, o4) : o4.push(s3), l3 = o4[0] || l3), (s3 = n.__b) && s3(r3);
    n: if ("function" == typeof N2) {
      v3 = e3.length;
      try {
        if (m3 = r3.props, M = (s3 = N2.prototype) && s3.render, C3 = (s3 = N2.contextType) && f4[s3.__c], j2 = s3 ? C3 ? C3.props.value : s3.__ : f4, (w2 = i3.__c) ? (r3.__c = w2, 2 & w2.__g && (w2.__g |= 1)) : (M ? r3.__c = w2 = new N2(m3, j2) : (r3.__c = w2 = new x(m3, j2), w2.constructor = N2, w2.render = G), C3 && C3.sub(w2), w2.state || (w2.state = {}), w2.__n = f4, w2.__g |= 8, w2.__h = [], w2.__k = []), M && (w2.__s || (w2.__s = w2.state), N2.getDerivedStateFromProps && (w2.__s == w2.state && (w2.__s = _({}, w2.__s)), _(w2.__s, N2.getDerivedStateFromProps(m3, w2.__s)))), d3 = w2.props, k2 = w2.state, w2.__v = r3, i3.__c) {
          if (m3 !== d3 && M && !N2.getDerivedStateFromProps && w2.componentWillReceiveProps && w2.componentWillReceiveProps(m3, j2), r3.__v == i3.__v && !(8 & w2.__g) || !(4 & w2.__g) && w2.shouldComponentUpdate && false === w2.shouldComponentUpdate(m3, w2.__s, j2)) {
            r3.__v != i3.__v && (w2.props = m3, w2.state = w2.__s, w2.__g &= -9), r3.__e = i3.__e, r3.__k = i3.__k, r3.__k.some(function(n2) {
              n2 && (n2.__ = r3);
            }), y.push.apply(w2.__h, w2.__k), w2.__k = [], w2.__h.length && e3.push(w2), l3 = S(i3);
            break n;
          }
          w2.componentWillUpdate && w2.componentWillUpdate(m3, w2.__s, j2), M && w2.componentDidUpdate && w2.__h.push(function() {
            w2.componentDidUpdate(d3, k2, b);
          });
        } else M && !N2.getDerivedStateFromProps && w2.componentWillMount && w2.componentWillMount(), M && w2.componentDidMount && w2.__h.push(w2.componentDidMount);
        w2.context = j2, w2.props = m3, w2.__P = t3, w2.__g &= -5, H2 = n.__r, I2 = M ? 1 : 25;
        do {
          w2.__g &= -9, H2 && H2(r3), s3 = w2.render(w2.props, w2.state = w2.__s, w2.context);
        } while (8 & w2.__g && --I2);
        M && (y.push.apply(w2.__h, w2.__k), w2.__k = []), w2.state = w2.__s, w2.getChildContext && (f4 = _({}, f4, w2.getChildContext())), M && i3.__c && w2.getSnapshotBeforeUpdate && (b = w2.getSnapshotBeforeUpdate(d3, k2)), q = s3 && s3.type === $ && null == s3.key ? s3.props.children : s3, m3.__P && (s3 = l3, u3 = (t3 = m3.__P).namespaceURI, c3 = o4 = null, i3.props && i3.props.__P != t3 && (i3.__k.some(function(n2) {
          n2 && F(n2, n2);
        }), i3.__k = null), l3 = i3.__k && S(i3, 0)), l3 = L(t3, q, r3, i3, f4, u3, o4, e3, l3, c3, a4), m3.__P && (r3.__e = null, l3 = s3), r3.__u &= -161, p3 && p3.some(g), w2.__h.length && e3.push(w2), 1 & w2.__g && (w2.__g &= -4);
      } catch (t4) {
        if (e3.length = v3, r3.__v = null, c3 || o4) if (t4 && t4.then) {
          if (r3.__u |= 128 | c3, o4) {
            for (~(P3 = o4.indexOf(l3 || void 0)) || (P3 = o4.length); (T2 = o4[P3 - 1]) && 8 == T2.nodeType; ) P3--;
            for (; P3 < o4.length; P3++) if (T2 = o4[P3]) if (o4[P3] = null, A3) {
              if (T2 == O4) break;
            } else {
              if (8 != T2.nodeType) break;
              T2.data.startsWith("$s") && (O4 = V(A3 = T2));
            }
          }
          if (!A3) {
            for (; l3 && 8 == l3.nodeType && l3.nextSibling; ) l3 = l3.nextSibling;
            A3 = l3;
          }
          (s3 = V(A3 = r3.__c.__z || (r3.__c.__z = A3))) ? (r3.__e = A3, l3 = s3) : r3.__e = l3, l3 = l3 && l3.nextSibling;
        } else o4 && o4.some(g);
        else r3.__e = i3.__e;
        r3.__k || (r3.__k = i3.__k || []), r3.__k.some(function(n2) {
          n2 && (n2.__ = r3);
        }), t4 && t4.then || z(r3), (s3 = i3.__c) && s3.__v != r3 && ((r3.__c = s3).__v = r3), n.__e(t4, r3, i3);
      }
    } else l3 = r3.__e = D(i3.__e, r3, i3, f4, u3, o4, e3, c3, a4, t3);
    return (s3 = n.diffed) && s3(r3), l3;
  }
  function V(n2, t3) {
    if (n2 && 8 == n2.nodeType && n2.data.startsWith("$s")) for (var r3 = 1; n2 = n2.nextSibling; ) {
      if (8 == n2.nodeType) {
        if (n2.data.startsWith("$s")) r3++;
        else if (n2.data.startsWith("/$s") && !--r3) return n2;
      }
      t3 && t3.push(n2);
    }
  }
  function z(n2) {
    n2 && (n2.__c && (n2.__c.__g |= 4), n2.__k && n2.__k.some(z));
  }
  function B(t3, r3, i3) {
    for (var f4 = 0; f4 < i3.length; ) E(i3[f4++], i3[f4++], i3[f4++]);
    n.__c && n.__c(r3, t3), t3.some(function(r4) {
      try {
        t3 = r4.__h, r4.__h = [], t3.some(function(n2) {
          n2.call(r4);
        });
      } catch (t4) {
        n.__e(t4, r4.__v);
      }
    });
  }
  function D(t3, r3, i3, f4, u3, o4, e3, l3, c3, a4) {
    var s3, h3, y3, w2, _3, k2, b, m3, M = i3.props || p, $3 = r3.props, x3 = r3.type;
    if ("svg" == x3 ? u3 = "http://www.w3.org/2000/svg" : "math" == x3 ? u3 = "http://www.w3.org/1998/Math/MathML" : u3 || (u3 = "http://www.w3.org/1999/xhtml"), o4) {
      for (s3 = 0; s3 < o4.length; s3++) if ((_3 = o4[s3]) && (x3 ? _3.localName == x3 : 3 == _3.nodeType)) {
        t3 = _3, o4[s3] = null;
        break;
      }
    }
    if (!t3) {
      if (m3 = a4.ownerDocument || document, !x3) return m3.createTextNode($3);
      t3 = m3.createElementNS(u3, x3, $3.is ? $3 : a4), l3 && (n.__m && n.__m(r3, o4), l3 = false), o4 = null;
    }
    if (x3) {
      if (a4 = "template" == x3 && t3.content || t3, o4 = "textarea" == x3 && null != $3.defaultValue ? null : o4 && d.call(a4.childNodes), !l3 && o4) for (M = {}, s3 = 0; s3 < t3.attributes.length; s3++) M[(_3 = t3.attributes[s3]).name] = _3.value;
      for (s3 in M) _3 = M[s3], "dangerouslySetInnerHTML" == s3 ? y3 = _3 : "children" == s3 || s3 in $3 || "value" == s3 && "defaultValue" in $3 || "checked" == s3 && "defaultChecked" in $3 || P(t3, s3, null, _3, u3);
      for (s3 in $3) _3 = $3[s3], "children" == s3 ? w2 = _3 : "dangerouslySetInnerHTML" == s3 ? h3 = _3 : "value" == s3 ? k2 = _3 : "checked" == s3 ? b = _3 : l3 && "function" != typeof _3 || M[s3] === _3 || P(t3, s3, _3, M[s3], u3);
      h3 ? (l3 || y3 && (h3.__html == y3.__html || h3.__html == t3.innerHTML) || (t3.innerHTML = h3.__html), r3.__k = []) : (y3 && (t3.textContent = ""), ("foreignObject" == x3 || "http://www.w3.org/1998/Math/MathML" == u3 && v.test(x3)) && (u3 = "http://www.w3.org/1999/xhtml"), L(a4, w2, r3, i3, f4, u3, o4, e3, o4 ? o4[0] : i3.__k && S(i3, 0), l3, c3), o4 && o4.some(g)), l3 && "textarea" != x3 || (s3 = "value", "progress" == x3 && null == k2 ? t3.removeAttribute(s3) : null == k2 || k2 === t3[s3] && ("progress" != x3 || k2) || P(t3, s3, k2, M[s3], u3), s3 = "checked", null != b && b != t3[s3] && P(t3, s3, b, M[s3], u3));
    } else M === $3 || l3 && t3.data == $3 || (t3.data = $3);
    return t3;
  }
  function E(t3, r3, i3, f4) {
    try {
      "function" == typeof t3 ? r3 ? r3.__x = t3(r3) || 1 : f4 && (f4 = f4.__c || f4.__e) && (r3 = f4.__x) && (f4.__x = null, "function" == typeof r3 ? r3() : t3(null)) : t3.current = r3;
    } catch (t4) {
      n.__e(t4, i3);
    }
  }
  function F(t3, r3, i3) {
    var f4, u3, o4, e3;
    if (n.unmount && n.unmount(t3), !(f4 = t3.ref) || f4.current && f4.current != t3.__e || E(f4, null, r3, t3), f4 = t3.__c) {
      if (f4.componentWillUnmount) try {
        f4.componentWillUnmount();
      } catch (t4) {
        n.__e(t4, r3);
      }
      f4.__P = f4.__n = null;
    }
    if (f4 = t3.__k) for (e3 = 0; e3 < f4.length; e3++) f4[e3] && F(f4[e3], r3, "function" != typeof t3.type || i3 && !t3.props.__P);
    i3 || ((f4 = t3.__c) && (f4 = f4.__z) && (u3 = V(f4, o4 = [])) && (f4 == t3.__e && o4.some(g), g(u3), g(f4)), g(t3.__e)), t3.__e = t3.__c = t3.__ = null;
  }
  function G(n2, t3, r3) {
    return this.constructor(n2, r3);
  }
  function J(t3, r3) {
    var i3, f4, u3, o4;
    n.__ && n.__(t3, r3), 9 == r3.nodeType && (r3 = r3.documentElement), f4 = (i3 = t3 && 32 & t3.__u) ? null : r3.__k, r3.__k = m($, { children: [t3] }), u3 = [], o4 = [], N(r3, r3.__k, f4 || p, p, r3.namespaceURI, f4 ? null : r3.firstChild ? d.call(r3.childNodes) : null, u3, f4 ? f4.__e : r3.firstChild, i3, o4), B(u3, r3.__k, o4), r3.__k.props.children = null;
  }
  n = { __e: function(n2, t3, r3, i3) {
    for (var f4, o4, e3; t3 = t3.__; ) if ((f4 = t3.__c) && (t3 = f4.__v) && !(1 & f4.__g)) {
      f4.__g |= 4;
      try {
        if ((e3 = (o4 = f4.constructor) && o4.getDerivedStateFromError) && f4.setState(o4.getDerivedStateFromError(n2)), f4.componentDidCatch && (f4.componentDidCatch(n2, i3 || {}), e3 = 1), e3 && 8 & f4.__g) return void (f4.__g |= 2);
      } catch (t4) {
        n2 = t4;
      }
    }
    throw u = 0, n2;
  } }, t = 0, r = function(n2) {
    return null != n2 && n2.constructor === h;
  }, x.prototype.setState = function(n2, t3) {
    var r3 = this.__s;
    r3 && r3 != this.state || (r3 = this.__s = _({}, this.state)), "function" == typeof n2 && (n2 = n2(_({}, r3), this.props)), n2 && (_(r3, n2), this.__v && (t3 && this.__k.push(t3), C(this)));
  }, x.prototype.forceUpdate = function(n2) {
    this.__v && (this.__g |= 4, n2 && this.__h.push(n2), C(this));
  }, x.prototype.render = $, i = [], u = 0, o = function(n2, t3) {
    return n2.__v.__b - t3.__v.__b;
  }, e = /* @__PURE__ */ Symbol(), l = /(PointerCapture)$|Capture$/i, c = 0, a = {}, s = 0;

  // src/root.ts
  function appDir() {
    const meta = document.querySelector('meta[name="vibegrant-root"]');
    const root2 = meta ? meta.getAttribute("content") || "" : "";
    if (root2.startsWith("/")) return (root2.endsWith("/") ? root2 : root2 + "/") + "app/";
    const path = new URL(document.baseURI).pathname;
    const last = path.slice(path.lastIndexOf("/") + 1);
    return last && !last.includes(".") ? path + "/" : path.slice(0, path.lastIndexOf("/") + 1);
  }
  var APP = appDir();
  var at = (rel) => APP + rel;

  // src/time.ts
  var reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  var calm = () => reduced.matches;
  var skew = 0;
  var now = () => Math.floor((Date.now() + skew) / 1e3);
  function heard(date) {
    const t3 = Date.parse(date || "");
    if (Number.isNaN(t3)) return;
    const s3 = t3 + 500 - Date.now();
    if (Math.abs(s3 - skew) > 2e3) skew = s3;
  }
  var parts = (s3) => [Math.floor(s3 / 86400), Math.floor(s3 % 86400 / 3600), Math.floor(s3 % 3600 / 60), s3 % 60];
  function dur(secs) {
    const s3 = Math.max(0, Math.round(secs));
    const [d3, h3, m3, sec] = parts(s3);
    const out = [];
    if (d3) out.push(`${d3} d`);
    if (h3) out.push(`${h3} h`);
    if (m3) out.push(`${m3} min`);
    if (sec && s3 < 3600) out.push(`${sec} s`);
    return out.join(" ") || "0 s";
  }
  function durWords(secs) {
    const s3 = Math.max(0, Math.round(secs));
    const [d3, h3, m3, sec] = parts(s3);
    const named = [[d3, "day"], [h3, "hour"], [m3, "minute"], [s3 < 3600 ? sec : 0, "second"]];
    return named.filter(([n2]) => n2).map(([n2, w2]) => `${n2} ${w2}${n2 === 1 ? "" : "s"}`).join(" ") || "0 seconds";
  }
  var UNIT = { s: 1, sec: 1, secs: 1, m: 60, min: 60, mins: 60, h: 3600, hr: 3600, hours: 3600, hour: 3600, d: 86400, day: 86400, days: 86400, w: 604800, week: 604800, weeks: 604800 };
  function parseDur(text) {
    let total = 0;
    for (const [, n2, u3] of String(text).matchAll(/(\d+)\s*([a-z]+)/g)) total += Number(n2) * (UNIT[u3] || 0);
    return total;
  }
  function leftText(secs) {
    if (secs <= 0) return "0:00";
    if (secs >= 3600) return `${Math.floor(secs / 3600)} h ${String(Math.floor(secs % 3600 / 60)).padStart(2, "0")} min`;
    if (calm() && secs >= 60) return `${Math.ceil(secs / 60)} min`;
    return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, "0")}`;
  }
  var clock = (t3) => new Date(t3 * 1e3).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  function day(t3) {
    const d3 = new Date(t3 * 1e3), n2 = new Date(now() * 1e3);
    const midnight = (x3) => new Date(x3.getFullYear(), x3.getMonth(), x3.getDate()).getTime();
    const days = Math.round((midnight(d3) - midnight(n2)) / 864e5);
    if (days === 0) return "";
    if (days === 1) return " tomorrow";
    if (days === -1) return " yesterday";
    return " " + d3.toLocaleDateString([], { weekday: "short", day: "numeric", month: "short" });
  }
  var at2 = (t3) => `${clock(t3)}${day(t3)}`;
  function agoText(t3) {
    const s3 = now() - t3;
    if (s3 < 10) return "just now";
    if (s3 < 60) return `${Math.floor(s3 / 10) * 10} s ago`;
    if (s3 < 3600) return `${Math.round(s3 / 60)} min ago`;
    if (s3 < 86400) return `${Math.round(s3 / 3600)} h ago`;
    return at2(t3).trim();
  }
  var shortDur = (s3) => s3 < 60 ? "less than 1 min" : dur(Math.round(s3 / 60) * 60);

  // src/api.ts
  var ApiError = class extends Error {
    constructor(message, more = {}) {
      super(message);
      this.status = 0;
      this.code = "";
      this.ref = "";
      this.retryAfter = 0;
      this.network = false;
      this.timeout = false;
      Object.assign(this, more);
    }
  };
  var Plain = class extends Error {
    constructor(plain) {
      super(plain);
      this.plain = plain;
    }
  };
  var Changed = class extends Error {
  };
  var on = { signedOut: () => {
  }, unavailable: () => {
  } };
  async function call(path, body, method) {
    let r3;
    const ac = new AbortController();
    const timer = setTimeout(() => ac.abort(), body === void 0 ? 1e4 : 45e3);
    try {
      r3 = await fetch(at("api/" + path), {
        method: method || (body === void 0 ? "GET" : "POST"),
        headers: body === void 0 ? {} : { "content-type": "application/json" },
        body: body === void 0 ? void 0 : JSON.stringify(body),
        credentials: "same-origin",
        cache: "no-store",
        signal: ac.signal
      });
    } catch (e3) {
      const timeout = ac.signal.aborted;
      throw new ApiError(timeout ? "no answer in time" : String(e3?.message || e3), { network: true, timeout });
    } finally {
      clearTimeout(timer);
    }
    heard(r3.headers.get("date"));
    if (r3.status === 204) return null;
    const j2 = await r3.json().catch(() => ({}));
    if (!r3.ok) {
      const err = j2 || {};
      if (r3.status === 401) on.signedOut();
      else if (r3.status === 503) on.unavailable();
      throw new ApiError(err.error || r3.statusText || `HTTP ${r3.status}`, { status: r3.status, code: err.code || "", ref: err.ref || "", retryAfter: Number(r3.headers.get("retry-after")) || 0 });
    }
    return j2;
  }
  var server = {
    me: () => call("me"),
    requests: () => call("requests"),
    links: () => call("links"),
    health: () => call("health"),
    loginStart: (person) => call("login/start", { person }),
    loginFinish: (ceremony2, credential) => call("login/finish", { ceremony: ceremony2, credential }),
    enrolStart: (person, code) => call("enrol/start", { person, code }),
    enrolFinish: (ceremony2, credential) => call("enrol/finish", { ceremony: ceremony2, credential }),
    logout: () => call("logout", {}),
    /** `ttl`: a shorter time than asked, as humantime text; null approves what was asked. */
    approveStart: (id, ttl) => call(`requests/${id}/approve`, { ttl }),
    linkStart: (setup) => call("links", setup),
    /** Finishes an approval (answers `status`) or a link (answers `url`). */
    actFinish: (ceremony2, credential) => call("act/finish", { ceremony: ceremony2, credential }),
    deny: (id) => call(`requests/${id}/deny`, {}),
    /** 204, or 202 with `code: "revocation_pending"`: the agent is cut off, the record follows. */
    revoke: (id) => call(`requests/${id}/revoke`, {}),
    linkRevoke: (id) => call(`links/${id}/revoke`, {}),
    pushList: () => call("push"),
    pushAdd: (sub) => call("push", sub),
    pushRemove: (which) => call("push", which, "DELETE")
  };
  function codeOf(e3) {
    if (!e3) return "unknown";
    if (e3 instanceof Changed) return "conflict";
    if (e3 instanceof Plain) return "plain";
    if (e3.name === "AbortError") return "passkey_cancelled";
    if (typeof DOMException !== "undefined" && e3 instanceof DOMException) {
      return { NotAllowedError: "passkey_not_done", InvalidStateError: "passkey_exists", SecurityError: "passkey_origin", NotSupportedError: "passkey_unsupported" }[e3.name] || "passkey_error";
    }
    if (!(e3 instanceof ApiError)) return "unknown";
    if (e3.network && navigator.onLine === false) return "offline";
    if (e3.network || e3.status === 502 || e3.status === 504) return "unreachable";
    if (e3.code in ERRORS) return e3.code;
    if (e3.status === 401) return "not_signed_in";
    if (e3.status === 503) return "storage_unavailable";
    return "unknown";
  }
  var ERRORS = {
    // from the browser
    plain: (_u, e3) => ({ text: e3.plain }),
    passkey_cancelled: (u3) => ({ text: `The passkey check was cancelled. ${u3}` }),
    passkey_not_done: (u3) => ({ text: `The passkey check did not finish: it was cancelled, it timed out, or your fingerprint, face or PIN was not accepted. ${u3} You can try again.` }),
    passkey_exists: () => ({ text: "This device already has a passkey for this name. Go back and sign in with it." }),
    passkey_origin: (u3) => ({ text: `Passkeys do not work at this web address. Open vibegrant at its usual address. ${u3}` }),
    passkey_unsupported: (u3) => ({ text: `This browser cannot use passkeys. Use a current browser on a device with a screen lock. ${u3}` }),
    passkey_error: (u3) => ({ text: `The passkey check failed. ${u3} You can try again.` }),
    offline: (u3) => ({ text: `This device is offline. ${u3} Go online, then try again.`, down: "offline" }),
    unreachable: (u3) => ({ text: `The vibegrant server does not answer. ${u3} Try again in a minute. If it keeps failing, tell your administrator.`, down: "server" }),
    // from the server: its stable codes
    not_signed_in: (u3) => ({ text: `Your sign-in has ended. ${u3} Sign in again.` }),
    forbidden: (u3) => ({ text: `You are not allowed to do this. ${u3} Your administrator decides who may approve what.` }),
    bad_origin: (u3) => ({ text: `vibegrant refused this because it did not come from its own page. ${u3} Reload the page and try again.` }),
    passkey_failed: (u3) => ({ text: `vibegrant did not accept the passkey check: your fingerprint, face or PIN was not confirmed, or this passkey is not known. ${u3} Try again. If it keeps failing, ask your administrator to check your passkey.` }),
    invalid_input: (u3, e3) => ({ text: `vibegrant did not accept these values${msg(e3) ? ` (${msg(e3)})` : ""}. ${u3} Change them and try again.` }),
    ceremony_expired: (u3) => ({ text: `The confirmation took longer than 5 minutes and has expired. ${u3} Press the button again.` }),
    not_found: (u3) => ({ text: `This is no longer open: another person decided it, or its time ran out. ${u3}`, gone: true }),
    conflict: (u3) => ({ text: `This changed while you were confirming. ${u3} Look at it again and decide.`, gone: true }),
    rate_limited: (u3, e3) => ({ text: `Too many tries. ${u3} Wait ${e3 instanceof ApiError && e3.retryAfter ? `${e3.retryAfter} seconds` : "a minute"}, then try again.` }),
    storage_unavailable: (u3) => ({ text: `vibegrant cannot reach its storage (OpenBao), which keeps the requests and hands out access. ${u3} Try again in a minute. If it keeps failing, tell your administrator.`, down: "storage" }),
    mint_failed: (u3) => ({ text: `vibegrant reached OpenBao, but OpenBao did not create the access in the cluster. ${u3} Trying again is unlikely to help. Give your administrator the reference below.` }),
    mint_unanswered: (u3) => ({ text: `vibegrant reached OpenBao, but OpenBao did not say in time whether it created the access in the cluster. ${u3} If it was created after all, nobody received it, and it ends by itself. You can try again. If it keeps failing, give your administrator the reference below.` }),
    unknown: (u3, e3) => ({ text: `vibegrant refused this${e3 instanceof ApiError && e3.status ? ` (code ${e3.status})` : ""}. ${u3} Try again. If it keeps failing, show the technical detail to your administrator.` })
  };
  var msg = (e3) => String(e3?.message || "");
  function explain(e3, undone = "Nothing was changed.") {
    const code = codeOf(e3);
    const x3 = ERRORS[code](undone, e3);
    const raw = code === "plain" || code === "passkey_cancelled" ? "" : msg(e3);
    return { code, raw, ref: e3 instanceof ApiError ? e3.ref : "", ...x3, text: x3.text.replace(/\s+/g, " ").trim() };
  }

  // src/model.ts
  var clean = (s3) => String(s3 ?? "").replace(/[\t\n\r]+/g, " ").replace(/[\u0000-\u001f\u007f-\u009f\u00ad\u061c\u180e\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff\ufff9-\ufffb]/g, "�");
  var HIGH = ["admin", "secrets", "node"];
  var MARKS = {
    admin: "full rights, can change who may do what",
    secrets: "reads passwords and keys",
    node: "reaches the servers themselves",
    exec: "runs commands inside running apps",
    writes: "changes and deletes things"
  };
  var MARK_SHORT = { admin: "full rights", secrets: "reads secrets", node: "reaches servers", exec: "runs commands", writes: "changes things" };
  var markShort = (x3) => MARK_SHORT[x3] || clean(x3);
  var markMeans = (x3) => MARKS[x3] || "a risk that your administrator marked";
  var riskOf = (marks) => {
    const m3 = marks || [];
    return m3.some((x3) => HIGH.includes(x3)) ? "high" : m3.length ? "raised" : "none";
  };
  var riskWords = (marks) => {
    const m3 = marks || [];
    return !m3.length ? "no marks" : `marked ${m3.join(", ")}`;
  };
  var kindRank = (e3) => !e3 ? 9 : { none: 0, raised: 1, high: 2 }[riskOf(e3.marks)] * 10 + e3.marks.length;
  var parseMax = (e3) => parseDur(e3.max_ttl);
  var durOfMax = (e3) => {
    const max = e3 ? parseMax(e3) : 0;
    return max ? `up to ${dur(max)}` : "as your administrator set";
  };
  var isHighKind = (e3) => riskOf(e3.marks) === "high" || (e3.quorum || 1) > 1;
  function kindOf(r3, t3) {
    if (r3.status === "pending") return r3.approved_by_me ? "mine" : "ask";
    if (r3.status === "approved") return r3.expires && r3.expires <= t3 ? "past" : "live";
    return "past";
  }
  function spanOf(r3) {
    const t3 = r3.approval_times[r3.approvals.length - 1];
    if (!r3.expires || !t3) return r3.ttl_seconds;
    return Math.max(1, Math.min(r3.ttl_seconds, r3.expires - t3));
  }
  var askedMore = (r3) => r3.asked_ttl_seconds && r3.asked_ttl_seconds > r3.ttl_seconds ? r3.asked_ttl_seconds : 0;
  function ranOf(r3) {
    const start = r3.approval_times[r3.approvals.length - 1];
    if (!r3.expires || !start) return null;
    const end = (r3.status === "revoked" || r3.status === "revoking") && r3.revoked_at ? Math.min(r3.revoked_at, r3.expires) : r3.expires;
    return Math.max(0, end - start);
  }
  function endedAt(r3) {
    if ((r3.status === "revoked" || r3.status === "revoking") && r3.revoked_at) return r3.revoked_at;
    if (r3.status === "approved" && r3.expires) return r3.expires;
    if (r3.status === "expired") return r3.expires || r3.created + 3600;
    if (r3.status === "denied" && r3.denied_at) return r3.denied_at;
    return r3.created;
  }
  var cutShort = (r3) => !!r3.expires && r3.status !== "pending" && spanOf(r3) < r3.ttl_seconds - 30;
  var LADDER = [600, 900, 1800, 3600, 7200, 14400, 28800, 43200, 86400];
  var presets = (asked) => [...LADDER.filter((x3) => x3 < asked).slice(-3), asked];
  var isWide = (r3) => r3.cluster_wide === true || r3.cluster_wide !== false && !r3.namespace;
  var whereText = (r3) => isWide(r3) ? "whole cluster" : `namespace ${clean(r3.namespace)}`;
  var nameOf = (r3) => `${clean(r3.entitlement)}, ${whereText(r3)}`;
  var needsMany = (r3) => (r3.quorum || 1) > 1;
  function pastKey(r3) {
    if (r3.status === "denied" || r3.status === "revoked" || r3.status === "revoking") return r3.status;
    return r3.expires ? "expired" : "lapsed";
  }
  var PAST_WORD = { denied: "Denied", revoked: "Stopped", revoking: "Stopping", expired: "Expired", lapsed: "Lapsed" };
  var pastWord = (r3) => PAST_WORD[pastKey(r3)];
  var enderOf = (r3) => (r3.status === "denied" ? r3.denied_by : r3.status === "revoked" || r3.status === "revoking" ? r3.revoked_by : null) || null;
  var linkOpen = (l3, t3) => l3.usable && l3.expires > t3;
  var linkWord = (l3) => l3._closed || l3.revoked ? "Closed" : l3.used >= l3.max_requests ? "Used up" : "Expired";
  function settingsOf(l3) {
    const span = l3.expires - l3.created;
    const valid = [["15m", 900], ["1h", 3600], ["8h", 28800]].reduce((best, v3) => Math.abs(v3[1] - span) < Math.abs(best[1] - span) ? v3 : best)[0];
    return { entitlements: l3.entitlements.slice(), max_requests: l3.max_requests, valid };
  }
  var orList = (names) => names.length <= 1 ? names.join("") : names.length > 4 ? `${names.slice(0, 3).join(", ")} or ${names.length - 3} others` : `${names.slice(0, -1).join(", ")} or ${names[names.length - 1]}`;
  var timesWord = (n2) => n2 === 1 ? "1 time" : `${n2} times`;
  var moreTimes = (n2) => n2 === 1 ? "1 more time" : `${n2} more times`;
  var initialOf = (p3) => clean(p3 || "?").slice(0, 1).toUpperCase();
  var period = (t3) => {
    const s3 = clean(t3).trim();
    return /[.!?]$/.test(s3) ? s3 : s3 + ".";
  };
  var nb = (t3) => String(t3 || "").length <= 22 ? " nb" : "";
  var keyShort = (fp) => keyText(clean(fp || "").slice(0, 16));
  function keyText(fp) {
    const s3 = clean(fp || "");
    return /^[0-9a-f]+$/i.test(s3) ? s3.replace(/(.{4})(?=.)/g, "$1 ") : s3;
  }

  // src/state.ts
  var S2 = {
    /** boot: nothing known yet; fail: the server did not answer; signin: signed out; app: signed in and loaded. */
    phase: "boot",
    bootSlow: false,
    bootFail: null,
    flash: "",
    me: null,
    requests: [],
    links: [],
    loaded: false,
    /** Set when the server's last try to create or remove access was refused by the cluster. */
    minting: null,
    view: "",
    target: null,
    access: null,
    linkOnly: false,
    follow: null,
    stage: null,
    moved: false,
    from: null,
    left: null,
    seeking: false,
    pastAll: false,
    prefill: null,
    /** How the current view came in: with a short move from the side it came from, or (null) at once. */
    motion: null,
    seq: 0,
    applied: 0,
    stale: null,
    lastOk: 0,
    edge: Infinity,
    linkEdge: Infinity,
    sync: "busy",
    push: { state: "checking" },
    /** Link id to link text, for the life of this page only: never written to storage. */
    issued: /* @__PURE__ */ new Map(),
    firstPaint: true,
    knownAsks: null,
    bumped: false,
    stepsSeen: false,
    stepsOpen: false,
    keep: null,
    warned: 0,
    making: null,
    makeNote: null,
    legend: null,
    say: "",
    toasts: [],
    lists: { need: [], mine: [], live: [], past: [], ready: [], unused: [] }
  };
  var U = /* @__PURE__ */ new Map();
  var LU = /* @__PURE__ */ new Map();
  var O2 = /* @__PURE__ */ new Map();
  var LO = /* @__PURE__ */ new Map();
  var slot = (m3, id) => {
    let u3 = m3.get(id);
    if (!u3) {
      u3 = {};
      m3.set(id, u3);
    }
    return u3;
  };
  var ui = (id) => slot(U, id);
  var lui = (id) => slot(LU, id);
  var me = () => S2.me;
  var isMe = (p3) => !!S2.me && p3 === S2.me.person;
  var who = (p3) => isMe(p3) ? `${p3} (you)` : p3;
  var entOf = (name) => S2.me?.entitlements.find((e3) => e3.name === name);
  var vm = (r3) => {
    const o4 = O2.get(r3.id);
    return o4 ? { ...r3, ...o4.patch, _opt: !!o4.hold } : r3;
  };
  var linkVm = (l3) => {
    const o4 = LO.get(l3.id);
    return o4 ? { ...l3, ...o4.patch, _opt: !!o4.hold } : l3;
  };
  var request = (id) => {
    const r3 = S2.requests.find((x3) => x3.id === id);
    return r3 ? vm(r3) : null;
  };
  var linkOf = (id) => {
    const l3 = S2.links.find((x3) => x3.id === id);
    return l3 ? linkVm(l3) : null;
  };
  var kind = (r3) => kindOf(r3, now());
  var isOpen = (l3) => linkOpen(l3, now());
  var mineLink = (l3) => !!l3 && isMe(l3.created_by);
  var reqsOf = (id) => S2.requests.filter((r3) => r3.link === id).map(vm).sort((a4, b) => b.created - a4.created);
  var waitingOn = (id) => S2.requests.filter((r3) => r3.link === id && r3.status === "pending").length;
  var restOf = (r3) => r3.approvers.filter((p3) => !r3.approvals.includes(p3) && !isMe(p3)).map(clean);
  var linkMarks = (l3) => [...new Set(l3.entitlements.flatMap((n2) => entOf(n2)?.marks || []))];
  var isWide2 = () => (document.getElementById("shell")?.clientWidth || 0) >= 896;
  var moreOpen = (u3) => u3.more === void 0 ? isWide2() : u3.more;
  var chosen = (r3, u3) => u3.ttl && u3.ttl < r3.ttl_seconds ? u3.ttl : r3.ttl_seconds;
  function accessOf(l3) {
    const reqs = reqsOf(l3.id);
    const by = (k2) => reqs.find((r3) => kind(r3) === k2);
    return { l: l3, reqs, cur: by("ask") || by("mine") || (!isOpen(l3) && reqs.length === 1 ? reqs[0] : null) };
  }
  function shown() {
    if (S2.access) {
      const l3 = linkOf(S2.access);
      if (!l3) return null;
      const a4 = accessOf(l3), rest = isOpen(l3) ? "ready" : "ended";
      if (S2.linkOnly) return { a: a4, l: l3, r: null, stage: rest, key: l3.id };
      const f4 = S2.follow ? a4.reqs.find((q) => q.id === S2.follow) : null;
      const r4 = f4 && !(a4.cur && kind(a4.cur) === "ask" && kind(f4) !== "ask") ? f4 : a4.cur;
      return { a: a4, l: l3, r: r4, stage: r4 ? kind(r4) : rest, key: r4 ? r4.id : l3.id };
    }
    const r3 = request(S2.target);
    return r3 ? { a: null, l: linkOf(r3.link), r: r3, stage: kind(r3), key: r3.id } : null;
  }
  var shownId = () => S2.view === "request" ? shown()?.key ?? null : null;
  function homeOf(x3) {
    if (S2.from) return S2.from;
    if (x3?.r && ui(x3.r.id).result) return "now";
    return x3 && (x3.stage === "past" || x3.stage === "ended") ? "history" : "now";
  }
  var sideView = () => S2.view === "request" ? homeOf(shown()) : null;
  function handover() {
    const p3 = S2.push;
    if ((p3.devices || []).some((d3) => d3.id !== p3.here)) return "Approve here, or from the notification on your other device. This view follows by itself.";
    return isWide2() ? "Approve here, or open vibegrant on your phone. This view follows by itself." : "";
  }
  var toastId = 0;
  var dropToast = (t3) => {
    S2.toasts = S2.toasts.filter((x3) => x3 !== t3);
    emit();
  };
  function leaveToast(t3) {
    if (!S2.toasts.includes(t3) || t3.leaving) return;
    if (calm()) {
      dropToast(t3);
      return;
    }
    t3.leaving = true;
    emit();
    setTimeout(() => dropToast(t3), 400);
  }
  function toast(text, { err = false, ms = 0, go = "", label = "" } = {}) {
    const t3 = { id: ++toastId, text, err, go, label, leaving: false };
    const same2 = S2.toasts.filter((x3) => x3.err === err);
    S2.toasts = [...S2.toasts.filter((x3) => x3.err !== err || same2.indexOf(x3) >= same2.length - 1), t3];
    setTimeout(() => leaveToast(t3), ms || (err ? 12e3 : 4e3));
  }
  var sayTimer = 0;
  function say(text) {
    S2.say = text;
    clearTimeout(sayTimer);
    sayTimer = window.setTimeout(() => {
      S2.say = "";
      emit();
    }, 6e3);
  }
  var STAGE_SAYS = {
    ask: "Your agent asked. Decide here.",
    mine: "Your approval is recorded. It waits for one more person.",
    live: "Approved. The access is live now.",
    past: "This access has ended.",
    ended: "This link has ended."
  };
  function stageTitle(x3) {
    const { r: r3, l: l3, stage } = x3;
    const names = r3 ? nameOf(r3) : l3.entitlements.map(clean).join(", ");
    const word = stage === "ask" ? "Decide" : stage === "mine" ? "Waiting for others" : stage === "live" ? "Live" : stage === "ready" ? "Link, waiting for an agent" : r3 ? pastWord(r3) : `Link, ${linkWord(l3).toLowerCase()}`;
    return `${word}: ${names}`;
  }
  var TITLE = { now: "Home", request: "Access", give: "Give an agent access", history: "History", settings: "Settings" };
  var titleOf = (v3) => TITLE[v3];
  function sortLists() {
    const L2 = { need: [], mine: [], live: [], past: [], ready: [], unused: [] };
    let edge = Infinity, linkEdge = Infinity;
    for (const r3 of S2.requests.map(vm)) {
      const k2 = kind(r3);
      if (k2 === "live") {
        L2.live.push(r3);
        edge = Math.min(edge, r3.expires);
      } else L2[k2 === "past" ? "past" : k2 === "mine" ? "mine" : "need"].push(r3);
    }
    for (const l3 of S2.links.map(linkVm)) {
      if (isOpen(l3)) {
        L2.ready.push(l3);
        linkEdge = Math.min(linkEdge, l3.expires);
      } else if (mineLink(l3) && !S2.requests.some((r3) => r3.link === l3.id)) L2.unused.push(l3);
    }
    L2.need.sort((a4, b) => a4.created - b.created);
    L2.mine.sort((a4, b) => a4.created - b.created);
    L2.live.sort((a4, b) => a4.expires - b.expires);
    L2.past.sort((a4, b) => endedAt(b) - endedAt(a4));
    L2.ready.sort((a4, b) => a4.expires - b.expires);
    L2.unused.sort((a4, b) => b.created - a4.created);
    const known = S2.knownAsks || /* @__PURE__ */ new Set();
    for (const r3 of L2.need) {
      if (known.has(r3.id) || S2.firstPaint || S2.view !== "history" && S2.view !== "settings") continue;
      toast(`${mineLink(linkOf(r3.link)) ? "Your agent" : "An agent"} asks for ${nameOf(r3)}. It needs you.`, { ms: 2e4, go: "#r=" + r3.id, label: "Open" });
    }
    if (S2.knownAsks && S2.knownAsks.size !== L2.need.length && !S2.firstPaint) S2.bumped = true;
    S2.knownAsks = new Set(L2.need.map((r3) => r3.id));
    S2.lists = L2;
    S2.edge = edge;
    S2.linkEdge = linkEdge;
  }
  function followAccess() {
    S2.moved = false;
    if (S2.view !== "request") return;
    const x3 = shown();
    if (!x3) {
      if (!S2.seeking) S2.stage = null;
      return;
    }
    const { r: r3, l: l3, stage } = x3;
    if (S2.access) S2.follow = r3 ? r3.id : null;
    const u3 = r3 ? ui(r3.id) : lui(l3.id);
    if (r3) {
      const got = r3.approvals.length, need = Math.max(r3.quorum || 1, got);
      let heard2 = "";
      if (u3.seen !== void 0 && got > u3.seen) {
        u3.slot = { from: u3.seen, at: performance.now() };
        const p3 = r3.approvals[got - 1];
        if (!isMe(p3)) heard2 = `${clean(p3)} approved. ${got} of ${need} approved.`;
      }
      if (u3.had === false && r3.delivered) heard2 = "The agent has fetched its access.";
      u3.seen = got;
      u3.had = !!r3.delivered;
      if (heard2 && !u3.busy) say(heard2);
    }
    const was = S2.stage;
    S2.stage = { key: S2.access || S2.target, stage };
    if (was && was.key === S2.stage.key && was.stage !== stage && !(r3 && u3.result) && !u3.busy) {
      say(stage === "ask" && !mineLink(l3) ? "An agent asked. Decide here." : STAGE_SAYS[stage] || "");
      S2.moved = true;
    }
  }
  var draw = () => {
  };
  var drawing = false;
  var again = false;
  function onChange(fn) {
    draw = fn;
  }
  function emit() {
    if (drawing) {
      again = true;
      return;
    }
    drawing = true;
    try {
      do {
        again = false;
        if (S2.phase === "app" && S2.loaded) {
          sortLists();
          followAccess();
        }
        const n2 = S2.lists.need.length;
        document.title = S2.phase === "app" && S2.view ? `${n2 ? `(${n2}) ` : ""}vibegrant: ${TITLE[S2.view]}` : "vibegrant";
        draw();
      } while (again);
    } finally {
      drawing = false;
    }
  }

  // src/webauthn.ts
  var b64u = {
    toBuf: (s3) => Uint8Array.from(atob(s3.replace(/-/g, "+").replace(/_/g, "/").padEnd(Math.ceil(s3.length / 4) * 4, "=")), (c3) => c3.charCodeAt(0)).buffer,
    from: (b) => btoa(String.fromCharCode(...new Uint8Array(b))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "")
  };
  var ceremony = null;
  var inCeremony = () => !!ceremony;
  function cancelCeremony() {
    if (ceremony) ceremony.abort();
  }
  async function withPasskey(fn) {
    if (!window.PublicKeyCredential || !navigator.credentials) throw new DOMException("no WebAuthn", "NotSupportedError");
    cancelCeremony();
    const ac = new AbortController();
    ceremony = ac;
    try {
      return await fn(ac.signal);
    } finally {
      if (ceremony === ac) ceremony = null;
    }
  }
  var descriptors = (list) => (list || []).map((c3) => ({ ...c3, id: b64u.toBuf(c3.id) }));
  var head = (c3) => ({ id: c3.id, rawId: b64u.from(c3.rawId), type: c3.type, extensions: c3.getClientExtensionResults() });
  function createPasskey(start) {
    return withPasskey(async (signal) => {
      const pk = start.options.publicKey;
      const publicKey = { ...pk, challenge: b64u.toBuf(pk.challenge), user: { ...pk.user, id: b64u.toBuf(pk.user.id) }, excludeCredentials: descriptors(pk.excludeCredentials) };
      const c3 = await navigator.credentials.create({ publicKey, signal });
      const r3 = c3.response;
      return { ...head(c3), response: { attestationObject: b64u.from(r3.attestationObject), clientDataJSON: b64u.from(r3.clientDataJSON) } };
    });
  }
  function assertPasskey(start) {
    return withPasskey(async (signal) => {
      const pk = start.options.publicKey;
      const publicKey = { ...pk, challenge: b64u.toBuf(pk.challenge), allowCredentials: descriptors(pk.allowCredentials) };
      const c3 = await navigator.credentials.get({ publicKey, signal });
      const r3 = c3.response;
      return {
        ...head(c3),
        response: {
          authenticatorData: b64u.from(r3.authenticatorData),
          clientDataJSON: b64u.from(r3.clientDataJSON),
          signature: b64u.from(r3.signature),
          userHandle: r3.userHandle ? b64u.from(r3.userHandle) : null
        }
      };
    });
  }

  // src/actions.ts
  var errNote = (lead, e3, undone) => ({ kind: "err", lead, ...explain(e3, undone) });
  var $2 = (sel) => document.querySelector(sel);
  var focus = (sel) => {
    $2(sel)?.focus({ preventScroll: true });
  };
  var store = {
    get: (key) => {
      try {
        return localStorage.getItem(key);
      } catch {
        return null;
      }
    },
    set: (key, value) => {
      try {
        localStorage.setItem(key, value);
      } catch {
      }
    }
  };
  async function sha256(text) {
    return new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
  }
  var hex = (bytes) => [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
  var pollTimer = 0;
  var inflight = 0;
  var syncHold = 0;
  function schedule() {
    clearTimeout(pollTimer);
    if (S2.phase !== "app" || document.hidden) return;
    const busy = S2.requests.some((r3) => r3.status === "pending" || r3.status === "approved" && !r3.delivered) || S2.links.some(isOpen);
    const x3 = S2.view === "request" ? shown() : null;
    const watching = S2.view === "request" && !!S2.stage && (["ready", "ask", "mine"].includes(S2.stage.stage) || S2.stage.stage === "live" && !!x3?.r && !x3.r.delivered);
    pollTimer = window.setTimeout(() => refresh({ poll: true }), S2.stale ? 8e3 : watching ? 2e3 : busy ? 5e3 : 2e4);
  }
  function setSync(state) {
    clearTimeout(syncHold);
    S2.sync = state;
    if (state === "done") syncHold = window.setTimeout(() => setSync("live"), 1400);
    emit();
  }
  async function refresh({ manual = false, poll = false } = {}) {
    if (!S2.me) return;
    if (poll && inflight) {
      schedule();
      return;
    }
    const seq = ++S2.seq;
    if (manual) setSync("busy");
    const slow = manual ? 0 : window.setTimeout(() => {
      if (S2.me && !S2.stale) setSync("busy");
    }, 500);
    inflight++;
    try {
      const [rs, ls, health] = await Promise.all([server.requests(), server.links(), server.health().catch(() => null)]);
      if (!S2.me || seq < S2.applied) return;
      S2.applied = seq;
      S2.requests = rs;
      S2.links = ls;
      S2.loaded = true;
      if (health) S2.minting = health.minting || null;
      for (const map of [O2, LO]) {
        for (const [id, o4] of map) {
          if (o4.wait) {
            const cur = rs.find((r3) => r3.id === id);
            if (!cur || cur.status !== "approved") map.delete(id);
            continue;
          }
          if (!o4.hold && o4.seq < seq) map.delete(id);
        }
      }
      const was = S2.stale;
      S2.stale = null;
      S2.lastOk = now();
      if (was) {
        toast(was.down === "offline" ? "Back online. The lists are live again." : was.down === "storage" ? "Storage (OpenBao) is back. The lists are live again." : "vibegrant answers again. The lists are live.");
        for (const u3 of [...U.values(), ...LU.values()]) if (u3.note && u3.note.down) u3.note = null;
      }
      setSync(manual ? "done" : "live");
      S2.firstPaint = false;
    } catch (e3) {
      if (!S2.me || e3 instanceof ApiError && e3.status === 401) return;
      if (seq >= S2.applied) {
        S2.stale = explain(e3, "");
        setSync("stale");
      }
    } finally {
      clearTimeout(slow);
      inflight--;
      if (!inflight && S2.me && S2.sync === "busy") setSync(S2.stale || !S2.lastOk ? "stale" : "live");
      schedule();
    }
  }
  on.signedOut = () => {
    if (S2.me) sessionEnded();
  };
  on.unavailable = () => {
    if (S2.me && !S2.stale) setTimeout(() => refresh(), 0);
  };
  var parentHash = () => S2.view === "request" ? homeOf(shown()) : S2.view === "give" ? "now" : null;
  var DEPTH = { request: 2, give: 2 };
  function route() {
    const h3 = location.hash.replace(/^#/, "");
    const m3 = h3.match(/(?:^|&)(r|a|l)=([\w-]{1,64})/);
    const prev = S2.view;
    const view = m3 ? "request" : h3 === "give" || h3 === "history" || h3 === "settings" ? h3 : "now";
    const target = m3 && m3[1] === "r" ? m3[2] : null, access = m3 && m3[1] !== "r" ? m3[2] : null;
    const linkOnly = !!m3 && m3[1] === "l";
    if (prev === "request") S2.left = shownId() || S2.target || S2.access;
    const asked = !!m3 && (target !== S2.target || access !== S2.access || linkOnly !== S2.linkOnly);
    if (target !== S2.target || access !== S2.access || linkOnly !== S2.linkOnly) {
      S2.linkOnly = linkOnly;
      S2.target = target;
      S2.access = access;
      S2.stage = null;
      S2.follow = null;
    }
    if (view === "request" && prev !== "request") S2.from = prev === "history" ? "history" : prev === "now" || prev === "give" ? "now" : null;
    if (view !== "request" || prev !== "request") {
      S2.follow = null;
      S2.stage = null;
    }
    S2.view = view;
    if (S2.phase !== "app") return;
    if (prev === "request" && (view !== "request" || asked)) {
      for (const u3 of U.values()) {
        u3.result = null;
        u3.arm = null;
        u3.edit = false;
      }
      for (const u3 of LU.values()) {
        u3.arm = null;
        u3.note = null;
      }
    }
    S2.toasts = S2.toasts.filter((t3) => !t3.go || !(view === "now" || t3.go === location.hash));
    if (prev && (prev !== view || asked) && (view === "request" || view === "give")) S2.toasts = S2.toasts.filter((t3) => t3.err || t3.go);
    if (prev !== view) S2.motion = prev && !calm() ? { back: (DEPTH[view] || 1) < (DEPTH[prev] || 1) } : null;
    emit();
    if (prev !== view) {
      window.scrollTo(0, 0);
      const row = prev === "request" && S2.left ? $2(`#view-${view} #r-${S2.left} .row, #view-${view} #l-${S2.left} .row`) : null;
      if (row) {
        row.focus({ preventScroll: true });
        row.scrollIntoView({ block: "nearest" });
      } else if (prev) focus("#h-" + view);
    }
    if (view === "request" && asked) {
      S2.seeking = !shown();
      refresh().then(() => {
        S2.seeking = false;
        emit();
      });
    }
    if (view === "settings" || view === "now") readPush().then((p3) => {
      if (S2.me && !S2.push.busy) {
        S2.push = { ...p3, note: S2.push.note };
        emit();
      }
    });
    schedule();
  }
  function tick() {
    if (S2.phase !== "app" || document.hidden) return;
    const t3 = now();
    if (t3 >= S2.edge) {
      emit();
      refresh();
    } else if (t3 >= S2.linkEdge) emit();
    const end = sessionEnd();
    if (end && end - t3 < 300 && end - t3 > 0 && S2.warned !== end) {
      S2.warned = end;
      toast("Your sign-in ends in 5 minutes. After that you sign in again with your passkey.", { ms: 12e3 });
      emit();
    }
  }
  var SINCE = "vibegrant-since";
  var storedName = () => store.get("vibegrant-name") || "";
  function rememberName(name) {
    store.set("vibegrant-name", name);
    store.set(SINCE, JSON.stringify({ person: name, at: Date.now() }));
  }
  function sessionEnd() {
    try {
      const v3 = JSON.parse(store.get(SINCE) || "null");
      return v3 && S2.me && v3.person === S2.me.person && v3.at + 12 * 36e5 > Date.now() ? Math.floor(v3.at / 1e3) + 12 * 3600 : null;
    } catch {
      return null;
    }
  }
  var NAMED = /(?:^#|&)[ral]=/;
  async function enter(welcome = "") {
    S2.firstPaint = true;
    S2.me = await server.me();
    if (S2.keep && S2.keep.person === S2.me.person) for (const [id, ttl] of S2.keep.ttl) ui(id).ttl = ttl;
    S2.keep = null;
    const [, push] = await Promise.all([refresh(), readPush().catch(() => ({ state: "off" }))]);
    if (!S2.me) return;
    S2.push = push;
    S2.phase = "app";
    S2.view = "";
    route();
    if (welcome && !stepsState().fresh) {
      toast(welcome);
      emit();
    }
    if (pushSupported()) navigator.serviceWorker.register(at("sw.js"), { scope: APP }).catch(() => {
    });
  }
  async function boot() {
    const slow = setTimeout(() => {
      S2.bootSlow = true;
      emit();
    }, 400);
    S2.phase = "boot";
    S2.bootFail = null;
    emit();
    try {
      await enter();
    } catch (e3) {
      S2.me = null;
      if (e3 instanceof ApiError && e3.status === 401) leave("");
      else {
        S2.phase = "fail";
        S2.bootFail = explain(e3, "");
      }
    } finally {
      clearTimeout(slow);
      S2.bootSlow = false;
      emit();
    }
  }
  function leave(flash) {
    cancelCeremony();
    clearTimeout(pollTimer);
    Object.assign(S2, {
      me: null,
      loaded: false,
      requests: [],
      links: [],
      minting: null,
      issued: /* @__PURE__ */ new Map(),
      access: null,
      target: null,
      stage: null,
      follow: null,
      prefill: null,
      knownAsks: null,
      bumped: false,
      stepsSeen: false,
      stepsOpen: false,
      linkOnly: false,
      stale: null,
      firstPaint: true,
      from: null,
      making: null,
      makeNote: null,
      legend: null,
      say: "",
      lists: { need: [], mine: [], live: [], past: [], ready: [], unused: [] },
      push: { state: "checking" },
      view: "",
      phase: "signin"
    });
    S2.toasts = S2.toasts.filter((t3) => t3.err);
    U.clear();
    LU.clear();
    O2.clear();
    LO.clear();
    if (!NAMED.test(location.hash) && location.hash) {
      try {
        history.replaceState(null, "", location.pathname);
      } catch {
      }
    }
    S2.flash = flash || (NAMED.test(location.hash) ? "Sign in to open the request from your notification. It opens right after." : "");
    emit();
  }
  function sessionEnded() {
    if (!S2.me) return;
    const approving = [...U.values()].some((u3) => u3.busy && u3.busy.what === "approve");
    const ttl = /* @__PURE__ */ new Map();
    for (const [id, u3] of U) if (u3.ttl) ttl.set(id, u3.ttl);
    const person = S2.me.person;
    leave(approving ? "Your sign-in ended before the approval went through. Nothing was approved. Sign in, then approve again." : "Your sign-in has ended (it lasts 12 hours). Sign in again to go on.");
    S2.keep = { person, ttl };
  }
  async function signOut() {
    await server.logout();
    leave("You are signed out.");
  }
  function showResult(id, res) {
    ui(id).result = { ...res, at: performance.now() };
    emit();
    focus("#req .result");
    window.scrollTo(0, 0);
  }
  var same = (g3, r3, ttl) => !!g3 && g3.ttl_secs === ttl && g3.entitlement === r3.entitlement && (g3.namespace || "") === (r3.namespace || "") && g3.key_fingerprint === r3.key_fingerprint;
  async function approve(id) {
    const r3 = request(id), u3 = ui(id);
    if (!r3 || u3.busy || kind(r3) !== "ask") return;
    const ttl = chosen(r3, u3);
    u3.note = null;
    u3.arm = null;
    u3.kept = null;
    u3.busy = { what: "approve", phase: "prepare" };
    emit();
    try {
      const start = await server.approveStart(id, ttl < r3.ttl_seconds ? `${ttl}s` : null);
      if (u3.busy.cancelled) throw new DOMException("cancelled", "AbortError");
      if (!same(start.summary?.grant, r3, ttl)) throw new Changed("the request on the server differs from the one on screen");
      u3.busy = { what: "approve", phase: "passkey" };
      emit();
      const credential = await assertPasskey(start);
      u3.busy = { what: "approve", phase: "send" };
      emit();
      const res = await server.actFinish(start.ceremony, credential);
      const done2 = res.status === "approved";
      O2.set(id, { patch: { status: res.status, approved_by_me: true, approvals: [...r3.approvals, me().person], approval_times: [...r3.approval_times, now()], ttl_seconds: ttl, expires: done2 ? now() + ttl : null }, seq: S2.seq });
      u3.busy = null;
      u3.ttl = void 0;
      u3.edit = false;
      showResult(id, done2 ? { kind: "approved", word: "Approved", text: "" } : { kind: "waiting", word: "Waiting", text: "" });
      refresh();
    } catch (e3) {
      u3.busy = null;
      u3.note = errNote("Not approved.", e3, "Nothing was approved.");
      if (u3.note.code === "conflict") {
        await refresh();
        const fresh = request(id);
        const what = !fresh || fresh.status !== "pending" ? "It is no longer waiting." : fresh.ttl_seconds !== r3.ttl_seconds ? `Another approver shortened it: it is now for ${dur(fresh.ttl_seconds)}, not ${dur(r3.ttl_seconds)}.` : fresh.approvals.length !== r3.approvals.length ? "Another person approved it in the meantime." : "The confirmation was out of date.";
        u3.ttl = void 0;
        u3.edit = false;
        u3.note = { kind: "err", lead: "Not approved.", code: "conflict", raw: String(e3.message || ""), text: `This request changed while you were confirming. ${what} Nothing was approved. Look at it again and decide.` };
      }
      emit();
      if (u3.note.gone || u3.note.down || u3.note.code === "mint_failed" || u3.note.code === "mint_unanswered") refresh();
    }
  }
  async function settle(id, what, closeToo = "") {
    const r3 = request(id), u3 = ui(id);
    if (!r3 || u3.busy) return;
    const done2 = what === "deny" ? "Denied" : "Stopped";
    u3.arm = null;
    u3.note = null;
    u3.kept = null;
    u3.busy = { what };
    u3.edit = false;
    const o4 = { patch: what === "deny" ? { status: "denied", denied_by: me().person } : { status: "revoked" }, hold: true, seq: Infinity, wait: false };
    O2.set(id, o4);
    u3.fresh = { what: o4.patch.status, at: performance.now() };
    const here = shownId() === id;
    if (here) showResult(id, { kind: o4.patch.status, word: done2, pending: true, text: "" });
    else {
      emit();
      focus("#h-now");
    }
    try {
      const res = what === "deny" ? await server.deny(id) : await server.revoke(id);
      o4.hold = false;
      o4.seq = S2.seq;
      u3.busy = null;
      if (u3.result) u3.result.pending = false;
      if (res && res.code === "revocation_pending") {
        o4.patch = { status: "revoking", revoked_by: me().person, revoked_at: now() };
        o4.wait = true;
      }
      if (!here) toast(what === "deny" ? `Denied ${nameOf(r3)}.` : `Stopped ${nameOf(r3)}. The agent has lost this access.`);
      emit();
      if (closeToo) await closeLink(closeToo, true);
      refresh();
    } catch (e3) {
      O2.delete(id);
      u3.busy = null;
      u3.fresh = null;
      u3.result = null;
      const x3 = explain(e3, what === "deny" ? "The request is still waiting." : "The access is still active.");
      u3.note = { kind: "err", where: "minor", lead: `Not ${done2.toLowerCase()}.`, ...x3 };
      if (!here) toast(`Not ${done2.toLowerCase()}: ${nameOf(r3)}. ${x3.text}`, { err: true });
      emit();
      refresh();
    }
  }
  var KEPT = { deny: "Nothing was denied.", revoke: "The access keeps running.", close: "The link stays open." };
  function touch(id, isLink, change, key) {
    const u3 = isLink ? lui(id) : ui(id);
    u3.kept = null;
    change(u3);
    emit();
    if (key) focus(`#req [data-k="${key}"]`);
  }
  var arm = (id, isLink, what) => touch(id, isLink, (u3) => {
    u3.arm = what;
    u3.edit = false;
    if (u3.note && (u3.note.where === "minor" || u3.note.where === "copy")) u3.note = null;
  }, "keep");
  var keep = (id, isLink) => touch(id, isLink, (u3) => {
    u3.kept = u3.arm ? KEPT[u3.arm] : null;
    u3.arm = null;
  }, "arm");
  function toggleMore(id, isLink) {
    touch(id, isLink, (u3) => {
      u3.more = !moreOpen(u3);
    }, "more");
    document.getElementById("m-" + id)?.scrollIntoView({ block: "nearest", behavior: calm() ? "auto" : "smooth" });
  }
  function toggleEdit(id) {
    touch(id, false, (u3) => {
      u3.edit = !u3.edit;
      u3.arm = null;
    });
    focus(ui(id).edit ? "#req .presets input:checked" : '#req [data-k="edit"]');
  }
  var toggleTip = (id, mark) => touch(id, false, (u3) => {
    u3.tip = u3.tip === mark ? null : mark;
  }, "tip-" + clean(mark));
  function cancelApprove(id) {
    const u3 = ui(id);
    if (u3.busy) {
      u3.busy.cancelled = true;
      if (u3.busy.phase === "prepare") u3.busy.phase = "cancelling";
    }
    cancelCeremony();
    emit();
  }
  var done = () => {
    location.hash = S2.from || "now";
  };
  function again2(linkId) {
    const l3 = S2.links.find((x3) => x3.id === linkId);
    if (!l3) return;
    S2.prefill = settingsOf(l3);
    location.hash = "give";
  }
  async function closeLink(id, quiet = false) {
    const l3 = S2.links.find((x3) => x3.id === id), u3 = lui(id);
    if (!l3 || u3.busy) return;
    u3.arm = null;
    u3.note = null;
    u3.kept = null;
    u3.busy = { what: "close" };
    const o4 = { patch: { usable: false, _closed: true }, hold: true, seq: Infinity };
    LO.set(id, o4);
    u3.fresh = { what: "closed", at: performance.now() };
    const names = l3.entitlements.map(clean).join(", ");
    const refused = waitingOn(id);
    const here = S2.view === "request" && (S2.access === id || shown()?.l?.id === id);
    if (here) S2.stage = null;
    emit();
    if (here) focus("#h-request");
    try {
      await server.linkRevoke(id);
      o4.hold = false;
      o4.seq = S2.seq;
      u3.busy = null;
      S2.issued.delete(id);
      if (!quiet) toast(`Closed the link for ${names}.${refused ? ` ${refused === 1 ? "1 waiting request was" : `${refused} waiting requests were`} refused.` : " It takes no new requests."}`);
      emit();
      refresh();
    } catch (e3) {
      LO.delete(id);
      u3.busy = null;
      u3.fresh = null;
      const x3 = explain(e3, "The link is still open.");
      u3.note = { kind: "err", where: "minor", lead: "Not closed.", ...x3 };
      toast(`Not closed: the link for ${names}. ${x3.text}`, { err: true });
      emit();
      refresh();
    }
  }
  async function copyLink(id) {
    const url = S2.issued.get(id), u3 = lui(id);
    if (!url) return;
    let ok = false;
    try {
      await navigator.clipboard.writeText(url);
      ok = true;
    } catch {
      ok = false;
    }
    u3.kept = null;
    if (ok) {
      u3.copied = true;
      u3.fresh = { what: "copied", at: performance.now() };
      u3.note = { where: "copy", kind: "ok", lead: "Copied.", text: "Now paste it to your agent." };
      setTimeout(() => {
        u3.copied = false;
        emit();
      }, 4e3);
    } else u3.note = { where: "copy", kind: "err", lead: "Not copied.", text: "The browser did not allow it. The link is selected: copy it by hand." };
    emit();
    if (!ok) {
      const area = document.getElementById("link-url");
      if (area) {
        area.focus();
        area.select();
      }
    }
  }
  async function shareLink(id) {
    const url = S2.issued.get(id), u3 = lui(id);
    if (!url) return;
    u3.kept = null;
    try {
      await navigator.share({ title: "vibegrant link", text: url });
      u3.copied = true;
      u3.note = { where: "copy", kind: "ok", lead: "Shared.", text: "" };
    } catch (e3) {
      if (e3?.name === "AbortError") return;
      u3.note = { where: "copy", kind: "err", lead: "Not shared.", text: "The share sheet did not open. Use Copy instead." };
    }
    emit();
  }
  var defaultSetup = () => ({ entitlements: me().entitlements.filter((e3) => !isHighKind(e3)).map((e3) => e3.name), max_requests: 3, valid: "15m" });
  function giveNow() {
    const d3 = defaultSetup();
    if (!d3.entitlements.length) {
      location.hash = "give";
      return;
    }
    makeLink(d3, "home");
  }
  async function makeLink(setup, from) {
    if (S2.making) return;
    S2.makeNote = null;
    const step = (phase) => {
      S2.making = { from, phase };
      emit();
    };
    step("prepare");
    try {
      const start = await server.linkStart(setup);
      step("passkey");
      const credential = await assertPasskey(start);
      step("send");
      const res = await server.actFinish(start.ceremony, credential);
      const text = String(res.url);
      const id = await sha256(text.split("/l/")[1] || "").then(hex, () => "");
      if (id && !S2.links.some((l3) => l3.id === id)) {
        S2.links = [...S2.links, { id, created_by: me().person, created: now(), expires: now() + parseDur(setup.valid), entitlements: setup.entitlements, max_requests: setup.max_requests, used: 0, usable: true, revoked: false }];
      }
      if (id) S2.issued.set(id, text);
      S2.making = null;
      const steps = stepsState();
      if (!steps.first) saveSteps({ ...steps, made: true });
      if (!id) {
        await refresh();
        location.hash = "now";
        return;
      }
      try {
        if (S2.view === "give") history.replaceState(null, "", "#a=" + id);
        else history.pushState(null, "", "#a=" + id);
      } catch {
        location.hash = "a=" + id;
      }
      route();
      focus('#req [data-k="share"], #req [data-k="copy"]');
      refresh();
    } catch (e3) {
      S2.making = null;
      S2.makeNote = { from, note: errNote("No link was made.", e3, "") };
      emit();
    }
  }
  var stepsKey = (person) => "vibegrant-steps-" + person;
  function stepsState() {
    try {
      return JSON.parse(store.get(stepsKey(me().person)) || "{}") || {};
    } catch {
      return {};
    }
  }
  function saveSteps(v3, person = me().person) {
    store.set(stepsKey(person), JSON.stringify(v3));
  }
  function openLegend(first) {
    S2.legend = { first };
    store.set("vibegrant-legend-" + me().person, "1");
    try {
      history.pushState({ vgLegend: 1 }, "");
    } catch {
    }
    emit();
  }
  function legendClosed() {
    try {
      if (history.state?.vgLegend) history.back();
    } catch {
    }
  }
  var pushSupported = () => "serviceWorker" in navigator && "PushManager" in window && "Notification" in window;
  var PUSH_TEXT = {
    checking: "Checking",
    on: "This device tells you when an agent asks.",
    off: "You see a request only while vibegrant is open.",
    unknown: "Cannot check right now: the list of devices did not load.",
    blocked: "Blocked by this browser. Allow notifications for this site in the browser settings, then turn on here.",
    unsupported: "Not possible in this browser. On an iPhone or iPad, add vibegrant to the home screen first and open it from there."
  };
  async function browserSub() {
    try {
      const reg = await navigator.serviceWorker.getRegistration(APP);
      return reg ? await reg.pushManager.getSubscription() : null;
    } catch {
      return null;
    }
  }
  async function readPush() {
    const devices = await server.pushList().catch(() => null);
    if (!pushSupported()) return { state: "unsupported", devices, here: null };
    const sub = await browserSub();
    const here = sub && window.crypto && crypto.subtle ? await sha256(sub.endpoint).then((d3) => hex(d3.slice(0, 8)), () => null) : null;
    if (Notification.permission === "denied") return { state: "blocked", devices, here: null };
    if (sub && devices && devices.some((d3) => d3.id === here)) return { state: "on", devices, here };
    if (sub && !devices) return { state: "unknown", devices, here };
    return { state: "off", devices, here: null };
  }
  async function reloadPush(note) {
    const p3 = await readPush();
    if (!S2.me) return;
    S2.push = { ...p3, note };
    emit();
  }
  async function togglePush() {
    const p3 = S2.push;
    if (p3.busy || p3.state === "checking") return;
    if (p3.state === "unsupported") {
      p3.note = { kind: "err", lead: "Not turned on.", text: PUSH_TEXT.unsupported };
      emit();
      return;
    }
    const turnOn = p3.state !== "on";
    p3.busy = true;
    p3.note = null;
    emit();
    let note = turnOn ? null : { kind: "ok", lead: "Turned off.", text: "Turn the switch on again to undo." };
    try {
      if (turnOn) {
        const reg = await navigator.serviceWorker.register(at("sw.js"), { scope: APP });
        const perm = await Notification.requestPermission();
        if (perm !== "granted") throw new Plain(perm === "denied" ? PUSH_TEXT.blocked : "You closed the browser's question without allowing notifications. Press the switch again and choose Allow.");
        await Promise.race([navigator.serviceWorker.ready, new Promise((ok) => setTimeout(ok, 4e3))]);
        let sub = await reg.pushManager.getSubscription();
        if (sub) await sub.unsubscribe();
        sub = await reg.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: b64u.toBuf(me().vapid) });
        const j2 = sub.toJSON();
        try {
          await server.pushAdd({ endpoint: j2.endpoint || "", p256dh: j2.keys?.p256dh || "", auth: j2.keys?.auth || "" });
        } catch (e3) {
          await sub.unsubscribe().catch(() => {
          });
          throw e3;
        }
      } else {
        const sub = await browserSub();
        if (sub) {
          await server.pushRemove({ endpoint: sub.endpoint });
          await sub.unsubscribe();
        }
      }
    } catch (e3) {
      const raw = String(e3?.message || "");
      const x3 = e3?.name === "NotAllowedError" ? { text: PUSH_TEXT.blocked, raw } : e3 instanceof ApiError && e3.code === "conflict" ? { text: "Notifications are already on for 10 devices. Remove one from the list below, then turn on here.", raw } : explain(e3, "");
      note = { kind: "err", lead: turnOn ? "Not turned on." : "Not turned off.", ...x3 };
    }
    await reloadPush(note);
  }
  async function removeDevice(id) {
    const p3 = S2.push;
    if (p3.busy || p3.removing) return;
    if (id === p3.here) {
      togglePush();
      return;
    }
    p3.removing = id;
    p3.note = null;
    emit();
    let note;
    try {
      await server.pushRemove({ id });
      note = { kind: "ok", lead: "Removed.", text: "That device gets no more notifications for you." };
    } catch (e3) {
      note = { kind: "err", lead: "Not removed.", ...explain(e3, "That device still gets your notifications.") };
    }
    await reloadPush(note);
  }
  function wire() {
    document.addEventListener("keydown", (ev) => {
      const t3 = ev.target;
      if (ev.repeat && (ev.key === "Enter" || ev.key === " ") && t3.closest?.("button, summary, a")) ev.preventDefault();
      if (ev.key !== "Escape" || S2.legend) return;
      const box = t3.closest?.(".slip, #req");
      const id = box?.dataset.id, u3 = !id ? null : S2.links.some((l3) => l3.id === id) ? lui(id) : ui(id);
      if (box && u3 && (u3.arm || u3.edit)) {
        const k2 = u3.arm ? "arm" : "edit";
        u3.arm = null;
        u3.edit = false;
        emit();
        box.querySelector(`[data-k="${k2}"]`)?.focus({ preventScroll: true });
      } else if (S2.phase === "app" && parentHash() && !inCeremony()) location.hash = parentHash();
    });
    window.addEventListener("hashchange", route);
    window.addEventListener("popstate", () => {
      if (S2.legend) document.querySelector("dialog[open]")?.close();
    });
    document.addEventListener("visibilitychange", () => {
      if (!document.hidden && S2.phase === "app") {
        tick();
        refresh();
      }
    });
    window.addEventListener("focus", () => {
      refresh({ poll: true });
    });
    window.addEventListener("online", () => {
      refresh();
    });
    window.addEventListener("offline", () => {
      refresh();
    });
    window.addEventListener("pageshow", (ev) => {
      if (ev.persisted) boot();
    });
    setInterval(tick, 1e3);
    if ("serviceWorker" in navigator) {
      navigator.serviceWorker.addEventListener("message", (ev) => {
        const d3 = ev.data || {};
        if (d3.type === "push") refresh();
        if (d3.type === "open" && typeof d3.request === "string" && /^[\w-]{1,64}$/.test(d3.request)) {
          if (shownId() === d3.request || location.hash === "#r=" + d3.request) refresh();
          else location.hash = "r=" + d3.request;
        }
      });
    }
  }

  // node_modules/preact/hooks/dist/hooks.mjs
  var t2;
  var r2;
  var u2;
  var o2 = Object.is;
  var i2 = 0;
  var f2 = [];
  var c2 = [];
  var e2 = n;
  var a2 = e2.__r;
  var v2 = e2.diffed;
  var l2 = e2.__c;
  var h2 = e2.unmount;
  function m2(n2) {
    var u3 = t2++;
    e2.__h && e2.__h(r2, u3, i2 || n2), i2 = 0;
    var o4 = r2.__H || (r2.__H = { __: [], __h: [] });
    return o4.__[u3] || (o4.__[u3] = {});
  }
  function s2(n2) {
    return i2 = 1, p2(D2, n2);
  }
  function p2(n2, t3, u3) {
    var i3, f4 = m2(2);
    return f4.t = n2, f4.__c || (f4.__ = [u3 ? u3(t3) : D2(void 0, t3), function(n3) {
      var t4 = (f4.__N || f4.__)[0], r3 = f4.t(t4, n3);
      o2(t4, r3) || (f4.__N = [r3, f4.__[1]], f4.__c.setState({}));
    }], f4.__c = r2, r2.__f || (r2.__f = true, r2.shouldComponentUpdate = (i3 = r2.shouldComponentUpdate, function(n3, t4, r3) {
      var u4 = this.__H;
      if (!u4) return true;
      var f5 = false, c3 = this.props != n3;
      if (u4.__.some(function(n4) {
        n4.__N && (f5 = true, o2(n4.__[0], n4.__N[0]) || (c3 = true));
      }), i3) {
        var e3 = i3.call(this, n3, t4, r3);
        return f5 ? e3 || c3 : e3;
      }
      return !f5 || c3;
    }))), f4.__;
  }
  function y2(n2, t3) {
    var u3 = m2(3);
    !e2.__s && C2(u3.__H, t3) && (u3.__P = true, u3.__ = n2, u3.u = t3, r2.__H.__h.push(u3));
  }
  function d2(n2, t3) {
    var u3 = m2(4);
    !e2.__s && C2(u3.__H, t3) && (u3.__P = false, u3.__ = n2, u3.u = t3, r2.__h.push(u3));
  }
  function _2(n2) {
    return i2 = 5, A2(function() {
      return { current: n2 };
    }, []);
  }
  function A2(n2, t3) {
    var r3 = m2(7);
    return C2(r3.__H, t3) && (r3.__ = n2(), r3.__H = t3), r3.__;
  }
  function x2(n2) {
    for (var t3, r3 = [], u3 = function() {
      try {
        z2(t3);
      } catch (u4) {
        n2 ? e2.__e(u4, { __: (t3 = t3.__P) && t3.__v }) : (t3.__c = function() {
          throw u4;
        }, r3.push(t3));
      }
    }; t3 = c2.shift(); ) u3();
    c2 = r3;
  }
  function O3() {
    var n2;
    do {
      for (x2(1); n2 = f2.shift(); ) {
        var t3 = n2.__H;
        if (n2.__P && t3) try {
          t3.__h.some(z2), t3.__h.some(B2), t3.__h = [];
        } catch (r3) {
          t3.__h = [], e2.__e(r3, n2.__v);
        }
      }
    } while (c2.length);
  }
  e2.__k = x2, e2.__r = function(n2) {
    a2 && a2(n2);
    var u3 = n2.__c, o4 = u3.__H;
    o4 && (r2 == u3 ? u3.__h = [] : (o4.__h.some(z2), o4.__h.some(B2)), o4.__h = [], o4.__.some(function(n3) {
      n3.__N && (n3.__ = n3.__N), n3.u = n3.__N = void 0;
    })), r2 = u3, t2 = 0;
  }, e2.diffed = function(n2) {
    v2 && v2(n2);
    var t3 = n2.__c;
    t3 && t3.__H && (t3.__H.__h.length && k(f2.push(t3)), t3.__H.__.some(function(n3) {
      n3.u && (n3.__H = n3.u);
    })), r2 = null;
  }, e2.__c = function(n2, t3) {
    t3.some(function(n3) {
      try {
        n3.__h.some(z2), n3.__h = n3.__h.filter(function(n4) {
          return !n4.__ || B2(n4);
        });
      } catch (t4) {
        n3.__h = [function() {
          throw t4;
        }];
      }
    }), l2 && l2(n2, t3);
  }, e2.unmount = function(n2) {
    h2 && h2(n2);
    var t3, r3, u3 = n2.__c;
    u3 && u3.__H && (u3.__H.__.some(function(u4) {
      try {
        if (u4.__P && u4.__c) {
          if (void 0 === r3) {
            for (r3 = n2.__; r3 && (!r3.__c || !r3.__c.__P); ) r3 = r3.__;
            r3 = r3 && r3.__c;
          }
          u4.__P = r3, k(c2.push(u4));
        } else z2(u4);
      } catch (n3) {
        t3 = n3;
      }
    }), u3.__H = void 0, t3 && e2.__e(t3, u3.__v));
  };
  var P2 = "function" == typeof requestAnimationFrame;
  function g2(n2) {
    var t3 = function() {
      clearTimeout(r3), P2 && cancelAnimationFrame(u3), setTimeout(n2);
    }, r3 = setTimeout(t3, 35), u3 = P2 && requestAnimationFrame(t3);
  }
  function k(n2) {
    1 != n2 && u2 == e2.requestAnimationFrame || ((u2 = e2.requestAnimationFrame) || g2)(O3);
  }
  function z2(n2) {
    var t3 = n2.__c;
    "function" == typeof t3 && (n2.__c = void 0, t3());
  }
  function B2(n2) {
    n2.__c = n2.__();
  }
  function C2(n2, t3) {
    return !n2 || n2.length != t3.length || t3.some(function(t4, r3) {
      return !o2(t4, n2[r3]);
    });
  }
  function D2(n2, t3) {
    return "function" == typeof t3 ? t3(n2) : t3;
  }

  // node_modules/preact/jsx-runtime/dist/jsxRuntime.mjs
  var f3 = /* @__PURE__ */ Symbol.for("pv");
  var o3 = 0;
  function a3(t3, e3, n2, u3, a4, i3) {
    e3 || (e3 = {});
    var c3, l3, p3 = e3;
    if ("ref" in p3 && "function" != typeof t3) for (l3 in p3 = {}, e3) "ref" == l3 ? c3 = e3[l3] : p3[l3] = e3[l3];
    var s3 = { type: t3, props: p3, key: n2, ref: c3, __k: null, __: null, __b: 0, __e: null, __c: null, constructor: f3, __v: --o3, __i: -1, __u: 0 };
    return (a4 || i3) && (s3.__source = a4, s3.__self = i3), n.vnode && n.vnode(s3), s3;
  }

  // src/icons.tsx
  var CIRCLE = "M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z";
  var BELL = ["M3.5 11.5h9l-1.2-1.8V7a3.3 3.3 0 0 0-6.6 0v2.7z", "M6.8 13.5h2.4"];
  var EYE = "M1.8 8s2.3-4 6.2-4 6.2 4 6.2 4-2.3 4-6.2 4-6.2-4-6.2-4z";
  var ICONS = {
    plus: ["M8 3.5v9", "M3.5 8h9"],
    minus: ["M3.5 8h9"],
    link: ["M6.75 9.25l2.5-2.5", "M7.5 4.75 9 3.25a2.65 2.65 0 0 1 3.75 3.75L11.25 8.5", "M8.5 11.25 7 12.75a2.65 2.65 0 0 1-3.75-3.75L4.75 7.5"],
    settings: ["M2 5h6.5", "M11.5 5H14", "M2 11h2.5", "M7.5 11H14", "M8.5 5a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0z", "M4.5 11a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0z"],
    wait: ["M4 2.5h8", "M4 13.5h8", "M5 2.5v2.2L8 8l3-3.3V2.5", "M5 13.5v-2.2L8 8l3 3.3v2.2"],
    live: [{ f: "M8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z" }, "M4.1 4.1a5.5 5.5 0 0 0 0 7.8", "M11.9 4.1a5.5 5.5 0 0 1 0 7.8"],
    clock: [CIRCLE, "M8 5v3.2l2.2 1.3"],
    check: ["M3 8.5l3.2 3.2L13 4.8"],
    x: ["M4 4l8 8", "M12 4l-8 8"],
    revoke: [CIRCLE, "M4.2 4.2l7.6 7.6"],
    exec: ["M2.5 3.5h11v9h-11z", "M5 6.5l2 1.75-2 1.75", "M8.5 10h2.5"],
    writes: ["M3 13l.6-3.1 7-7 2.5 2.5-7 7z", "M9.2 4.3l2.5 2.5"],
    secrets: ["M5.25 8a2.75 2.75 0 1 0 0 5.5 2.75 2.75 0 0 0 0-5.5z", "M7.2 8.8l5.8-5.8", "M11 5l1.5 1.5", "M9.5 6.5l1 1"],
    admin: ["M2.5 12.5h11", "M2.5 12.5 2 5l3.5 3L8 3.5 10.5 8 14 5l-.5 7.5"],
    node: ["M2.5 3h11v4h-11z", "M2.5 9h11v4h-11z", "M4.5 5H6", "M4.5 11H6"],
    mark: ["M8 2.5l6 11H2z", "M8 6.5v3.5", "M8 11.5v.6"],
    bell: BELL,
    "bell-off": [...BELL, "M3 3l10 10"],
    copy: ["M5.5 5.5h8v8h-8z", "M10.5 5.5v-3h-8v8h3"],
    chev: ["M4 6l4 4 4-4"],
    back: ["M10 3.5 5.5 8l4.5 4.5"],
    agent: ["M2.5 3h11v7.5H8l-3 2.5v-2.5H2.5z"],
    person: ["M8 8.2a2.8 2.8 0 1 0 0-5.6 2.8 2.8 0 0 0 0 5.6z", "M2.8 13.5c.5-2.4 2.4-3.6 5.2-3.6s4.7 1.2 5.2 3.6"],
    eye: [EYE, "M8 6.3a1.7 1.7 0 1 0 0 3.4 1.7 1.7 0 0 0 0-3.4z"],
    robot: ["M3.5 5.5h9v7.5h-9z", "M8 5.5V3.2", { f: "M8 1.6a1.1 1.1 0 1 0 0 2.2 1.1 1.1 0 0 0 0-2.2z" }, { f: "M5.4 8.6a1 1 0 1 0 2 0 1 1 0 1 0-2 0z" }, { f: "M8.6 8.6a1 1 0 1 0 2 0 1 1 0 1 0-2 0z" }, "M6.2 11h3.6", "M1.8 8v2.5", "M14.2 8v2.5"],
    filter: ["M2 3.5h12L9.5 8.6v3.6l-3 1.3V8.6z"],
    closes: ["M2 8h8.5", "M7.5 4.8 10.7 8l-3.2 3.2", "M13.5 3v10"],
    choose: ["M2.5 4.3l1.4 1.4L6.3 3", "M8.5 4.5h5", "M2.5 10.8l1.4 1.4 2.4-2.7", "M8.5 11h5"],
    clipboard: ["M4 3.5h8v10H4z", "M6 3.5v-1.2h4v1.2", "M6 7.5l1.4 1.4L10 6.4"],
    arrow: ["M2.5 8h11", "M9.5 4 13.5 8l-4 4"],
    "eye-off": [EYE, "M3 3l10 10"]
  };
  var markIcon = (mark) => ["admin", "secrets", "node", "exec", "writes"].includes(mark) ? mark : "mark";
  function Icon({ name, class: cls, style }) {
    return /* @__PURE__ */ a3("svg", { viewBox: "0 0 16 16", class: "ic" + (cls ? " " + cls : ""), style, "aria-hidden": "true", focusable: "false", children: ICONS[name].map((p3) => typeof p3 === "string" ? /* @__PURE__ */ a3("path", { d: p3, fill: "none", stroke: "currentColor", "stroke-width": "1.5" }) : /* @__PURE__ */ a3("path", { d: p3.f, fill: "currentColor" })) });
  }
  var ticking = /* @__PURE__ */ new Set();
  setInterval(() => {
    if (!document.hidden) for (const f4 of ticking) f4();
  }, 1e3);
  function useTick() {
    const [, set] = s2(0);
    y2(() => {
      const f4 = () => set((n2) => n2 + 1);
      ticking.add(f4);
      return () => {
        ticking.delete(f4);
      };
    }, []);
  }
  function Ago({ t: t3 }) {
    useTick();
    return /* @__PURE__ */ a3("span", { "data-ago": t3, children: agoText(t3) });
  }
  function Left({ until, class: cls }) {
    useTick();
    return /* @__PURE__ */ a3("span", { class: cls, "data-x": "1", "data-until": until, children: leftText(until - now()) });
  }
  var RING = 2 * Math.PI * 6;
  var ringDash = (frac) => `${(Math.max(0, Math.min(1, frac)) * RING).toFixed(1)} ${RING.toFixed(1)}`;
  function Ring({ frac = 1, until, total }) {
    return until ? /* @__PURE__ */ a3(Draining, { until, total: total || 1 }) : /* @__PURE__ */ a3(RingOf, { share: frac });
  }
  function Draining({ until, total }) {
    useTick();
    return /* @__PURE__ */ a3(RingOf, { share: (until - now()) / total, until });
  }
  function RingOf({ share, until }) {
    return /* @__PURE__ */ a3("svg", { viewBox: "0 0 16 16", class: "ring", "aria-hidden": "true", focusable: "false", children: [
      /* @__PURE__ */ a3("circle", { cx: "8", cy: "8", r: "6", fill: "none", stroke: "currentColor", "stroke-width": "2", class: "ring-track" }),
      /* @__PURE__ */ a3("circle", { cx: "8", cy: "8", r: "6", fill: "none", stroke: "currentColor", "stroke-width": "2", transform: "rotate(-90 8 8)", "stroke-dasharray": ringDash(share), "data-until": until }),
      /* @__PURE__ */ a3("path", { d: "M8 5.4V8l1.7 1.2", fill: "none", stroke: "currentColor", "stroke-width": "1.2", "stroke-linecap": "round", class: "ring-hands" })
    ] });
  }

  // src/parts.tsx
  var Sr = ({ children }) => /* @__PURE__ */ a3("span", { class: "vh", children });
  function Btn({ class: cls, off, busy, onClick, children, ...rest }) {
    return /* @__PURE__ */ a3(
      "button",
      {
        type: "button",
        class: "btn" + (cls ? " " + cls : ""),
        "aria-busy": busy ? "true" : void 0,
        "aria-disabled": off ? "true" : void 0,
        onClick: (e3) => {
          if (!off && onClick) onClick(e3);
        },
        ...rest,
        children
      }
    );
  }
  function useAged(cls, age) {
    const first = _2(age);
    if (age === null || age === void 0) {
      first.current = null;
      return { class: cls };
    }
    if (first.current === null || first.current === void 0) first.current = age;
    return { class: cls + " is-fresh", style: first.current > 20 ? { "--age": `-${Math.round(first.current)}ms` } : void 0 };
  }
  var ageOf = (at3, max) => {
    const age = performance.now() - at3;
    return age < max ? age : null;
  };
  var freshAge = (u3, what) => u3.fresh && u3.fresh.what === what ? ageOf(u3.fresh.at, 700) : null;
  var STATE_ICON = { approved: "check", denied: "x", revoked: "revoke", revoking: "revoke", expired: "clock", lapsed: "wait", closed: "revoke", used: "check" };
  function Stamp({ s: s3, word, age, pending }) {
    return /* @__PURE__ */ a3("span", { ...useAged("stamp" + (pending ? " stamp-pending" : ""), age), "data-s": s3, children: [
      /* @__PURE__ */ a3(Icon, { name: STATE_ICON[s3] || "clock" }),
      word
    ] });
  }
  var END_ICON = { ...STATE_ICON };
  function EndWord({ s: s3, word, age }) {
    return /* @__PURE__ */ a3("p", { ...useAged("stamp end-word", age), "data-s": s3, children: [
      /* @__PURE__ */ a3(Icon, { name: END_ICON[s3] || "clock" }),
      word
    ] });
  }
  function FreshIcon({ name, age }) {
    const a4 = useAged("", age);
    return /* @__PURE__ */ a3(Icon, { name, class: a4.class.trim(), style: a4.style });
  }
  function NoteBox({ id, class: cls = "note", role = "status", note, children }) {
    return /* @__PURE__ */ a3("div", { id, class: cls + (note ? (note.kind === "ok" ? " is-ok" : " is-err") + " is-new" : ""), role, children: note ? [
      /* @__PURE__ */ a3("p", { children: [
        note.lead && /* @__PURE__ */ a3("strong", { children: [
          note.lead,
          " "
        ] }),
        note.text
      ] }),
      note.ref && /* @__PURE__ */ a3("p", { class: "ref", children: [
        "Reference for your administrator: ",
        /* @__PURE__ */ a3("span", { class: "word", children: note.ref })
      ] }),
      note.raw && /* @__PURE__ */ a3("details", { class: "raw", children: [
        /* @__PURE__ */ a3("summary", { children: "Technical detail" }),
        /* @__PURE__ */ a3("code", { children: note.code ? `${note.code}: ${note.raw}` : note.raw })
      ] })
    ] : children });
  }
  var FailLine = ({ note }) => note && note.where === "minor" ? /* @__PURE__ */ a3("p", { class: "fail-line", role: "alert", children: [
    /* @__PURE__ */ a3("strong", { children: [
      note.lead,
      " "
    ] }),
    note.text
  ] }) : null;
  function useFocusKept(box, fallback) {
    const active = document.activeElement;
    const held = _2(void 0);
    held.current = active && document.getElementById(box)?.contains(active) ? active.closest("[data-k]")?.dataset.k || null : void 0;
    d2(() => {
      const k2 = held.current, now2 = document.getElementById(box);
      if (k2 === void 0 || !now2 || now2.contains(document.activeElement)) return;
      const same2 = k2 ? now2.querySelector(`[data-k="${k2}"]`) : null;
      (same2 || (fallback ? document.querySelector(fallback) : null))?.focus({ preventScroll: true });
    });
  }
  function ArmBtn({ u: u3, what, labels, onArm }) {
    const open = u3.arm === what;
    return /* @__PURE__ */ a3(Btn, { "aria-expanded": open ? "true" : "false", off: open, onClick: onArm, "data-act": "arm", "data-arm": what, "data-k": "arm", children: [
      labels.icon && /* @__PURE__ */ a3(Icon, { name: labels.icon }),
      labels.ask
    ] }, "arm");
  }
  function ConfirmBox({ u: u3, what, labels, onKeep, onYes }) {
    if (u3.arm !== what) return null;
    return /* @__PURE__ */ a3("div", { class: "confirm-box", role: "group", "aria-label": labels.q, children: [
      /* @__PURE__ */ a3("p", { class: "confirm-q", children: labels.q }),
      /* @__PURE__ */ a3("div", { class: "confirm-go confirm-stack", children: [
        /* @__PURE__ */ a3(Btn, { class: "confirm", onClick: onYes, "data-act": what, "data-k": "yes", children: labels.yes }),
        /* @__PURE__ */ a3(Btn, { onClick: onKeep, "data-act": "keep", "data-k": "keep", children: labels.keep })
      ] })
    ] });
  }
  var MARK_WORDS = Object.entries(MARKS).map(([x3, means]) => [x3, means, markIcon(x3)]);
  function sortMarks(marks) {
    const order = Object.keys(MARKS), rank = (x3) => order.includes(x3) ? order.indexOf(x3) : order.length;
    return (marks || []).slice().sort((a4, b) => rank(a4) - rank(b));
  }
  function MarksBig({ marks, u: u3, onTip }) {
    const m3 = sortMarks(marks);
    if (!m3.length) return null;
    const open = u3.tip && m3.includes(u3.tip) ? u3.tip : null;
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("ul", { class: "marks marks-big", "aria-label": "What it can do", children: m3.map((x3) => /* @__PURE__ */ a3("li", { class: HIGH.includes(x3) ? "hi" : void 0, children: /* @__PURE__ */ a3(
        "button",
        {
          type: "button",
          class: "mark-btn",
          "aria-expanded": open === x3 ? "true" : "false",
          "aria-label": `${clean(x3)}: ${markMeans(x3)}`,
          onClick: () => onTip(x3),
          "data-act": "tip",
          "data-mark": x3,
          "data-k": "tip-" + clean(x3),
          children: [
            /* @__PURE__ */ a3(Icon, { name: markIcon(x3) }),
            /* @__PURE__ */ a3("b", { "data-x": "1", children: markShort(x3) })
          ]
        }
      ) })) }),
      open && /* @__PURE__ */ a3("p", { class: "tip", role: "status", children: [
        /* @__PURE__ */ a3("b", { "data-x": "1", children: clean(open) }),
        " ",
        markMeans(open)
      ] })
    ] });
  }
  function MarksSmall({ marks, bare }) {
    const m3 = sortMarks(marks);
    if (!m3.length) return null;
    if (bare) return /* @__PURE__ */ a3("span", { class: "marks-s marks-bare", "aria-hidden": "true", children: m3.map((x3) => /* @__PURE__ */ a3("span", { class: "mark-s" + (HIGH.includes(x3) ? " hi" : ""), "data-mark": x3, children: /* @__PURE__ */ a3(Icon, { name: markIcon(x3) }) })) });
    return /* @__PURE__ */ a3("span", { class: "marks-s", children: m3.map((x3) => /* @__PURE__ */ a3("span", { class: "mark-s" + (HIGH.includes(x3) ? " hi" : ""), "data-mark": x3, children: [
      /* @__PURE__ */ a3(Icon, { name: markIcon(x3) }),
      /* @__PURE__ */ a3("b", { "data-x": "1", children: markShort(x3) })
    ] })) });
  }
  function Asks({ l: l3 }) {
    const left = Math.max(0, l3.max_requests - l3.used);
    return /* @__PURE__ */ a3("span", { class: "askn", children: [
      /* @__PURE__ */ a3("span", { class: "asks-signs", "aria-hidden": "true", children: l3.max_requests <= 6 ? Array.from({ length: l3.max_requests }, (_3, i3) => /* @__PURE__ */ a3("span", { class: i3 < l3.used ? "is-used" : void 0, children: /* @__PURE__ */ a3(Icon, { name: "agent" }) })) : /* @__PURE__ */ a3("span", { children: /* @__PURE__ */ a3(Icon, { name: "agent" }) }) }),
      /* @__PURE__ */ a3("span", { class: "asks-n", "data-x": "1", children: l3.used ? `${left} of ${l3.max_requests} left` : l3.max_requests === 1 ? "1 request" : `${l3.max_requests} requests` })
    ] });
  }
  function Avatar({ p: p3, state, age }) {
    return /* @__PURE__ */ a3("span", { ...useAged("av" + (isMe(p3) ? " is-me" : "") + (state ? " is-" + state : ""), age), children: [
      /* @__PURE__ */ a3("span", { "data-x": "1", children: initialOf(p3) }),
      state === "done" && /* @__PURE__ */ a3("span", { class: "av-ok", children: /* @__PURE__ */ a3(Icon, { name: "check" }) })
    ] });
  }
  var OpenSlot = ({ mine, text, bare }) => /* @__PURE__ */ a3("span", { class: "av is-open" + (mine ? " is-me" : ""), children: bare ? text : text !== void 0 && /* @__PURE__ */ a3("span", { "data-x": "1", children: text }) });
  var Bot = ({ fetched }) => /* @__PURE__ */ a3("span", { class: "bot", children: [
    /* @__PURE__ */ a3(Icon, { name: "robot" }),
    fetched && /* @__PURE__ */ a3("span", { class: "av-ok", children: /* @__PURE__ */ a3(Icon, { name: "check" }) })
  ] });
  function Grid({ wide, idle, form }) {
    const one = form === "right" ? 5 : 7;
    return /* @__PURE__ */ a3("svg", { viewBox: form === "bare" ? "0 0 16 16" : form === "right" ? "0 0 19 16" : "0 0 16 19", class: "grid9" + (idle ? " is-idle" : "") + " is-" + form, "aria-hidden": "true", focusable: "false", children: [
      /* @__PURE__ */ a3("rect", { x: "0.75", y: "0.75", width: "14.5", height: "14.5", rx: "3", class: "g-box" }),
      Array.from({ length: 9 }, (_3, i3) => /* @__PURE__ */ a3("rect", { x: 2.6 + i3 % 3 * 3.9, y: 2.6 + Math.floor(i3 / 3) * 3.9, width: "3", height: "3", rx: "0.7", class: !idle && (wide || i3 === one) ? "is-lit" : "is-off" })),
      !wide && !idle && form !== "bare" && /* @__PURE__ */ a3("path", { d: form === "right" ? "M13.4 8H19" : "M8 13.4V19", class: "g-lead" })
    ] });
  }
  function TargetNode({ t: t3, compact, name }) {
    return /* @__PURE__ */ a3("span", { class: "dg-node dg-target", children: [
      /* @__PURE__ */ a3("span", { class: "dg-g", children: /* @__PURE__ */ a3(Grid, { wide: t3.wide, idle: t3.idle, form: compact ? "right" : "down" }) }),
      name ? /* @__PURE__ */ a3("span", { class: "dg-l", children: name }) : t3.wide ? /* @__PURE__ */ a3("span", { class: "dg-l", "data-x": "1", children: compact ? "cluster" : "whole cluster" }) : t3.names.length ? /* @__PURE__ */ a3("span", { class: "dg-l dg-name", "data-x": "1", children: t3.names.map(clean).join(", ") }) : null
    ] });
  }
  var LinkWire = ({ used, name }) => /* @__PURE__ */ a3("span", { class: "wire wire-link", "data-s": used ? "solid" : "dashed", children: [
    /* @__PURE__ */ a3("span", { class: "wire-line", children: /* @__PURE__ */ a3("span", { class: "wire-ic", children: /* @__PURE__ */ a3(Icon, { name: "link" }) }) }),
    name !== void 0 && /* @__PURE__ */ a3("span", { class: "dg-l", children: name })
  ] });
  function AccWire({ m: m3, labels = true }) {
    const slots = m3.slots.map((s3, i3) => s3.open ? s3.mine ? /* @__PURE__ */ a3(OpenSlot, { mine: true, text: initialOf(me().person) }) : /* @__PURE__ */ a3("span", { class: "av is-open", children: /* @__PURE__ */ a3(Icon, { name: "person" }) }) : /* @__PURE__ */ a3(Avatar, { p: s3.p, state: "done", age: m3.fresh && i3 >= m3.fresh.from ? m3.fresh.age : null }));
    const got = m3.slots.filter((s3) => !s3.open).length;
    const gate = slots.length ? /* @__PURE__ */ a3("span", { class: "gate", children: slots }) : null;
    const wire2 = (s3, line, label) => /* @__PURE__ */ a3("span", { class: "wire wire-acc", "data-s": s3, "data-cut": s3 === "cut" ? m3.cut || void 0 : void 0, children: [
      /* @__PURE__ */ a3("span", { class: "wire-line", children: line }),
      labels && label
    ] });
    if (m3.access === "gate") return wire2("gate", gate, m3.names ? /* @__PURE__ */ a3("span", { class: "dg-l", children: m3.names.acc }) : /* @__PURE__ */ a3("span", { class: "dg-l", children: [
      /* @__PURE__ */ a3("span", { "data-x": "1", children: `${got} of ${slots.length}` }),
      " approved",
      m3.gateNote && /* @__PURE__ */ a3("span", { class: "dg-note", children: m3.gateNote })
    ] }));
    if (m3.access === "live") return wire2("live", [/* @__PURE__ */ a3("span", { class: "pulse" }), gate], /* @__PURE__ */ a3("span", { class: "dg-l dg-live", children: "live" }));
    if (m3.access === "cut") {
      return wire2("cut", [
        got ? /* @__PURE__ */ a3("span", { class: "gate", children: slots.filter((_3, i3) => !m3.slots[i3].open) }) : null,
        /* @__PURE__ */ a3("span", { class: "cut-sign", "data-s": m3.cut || void 0, children: [
          /* @__PURE__ */ a3(Icon, { name: END_ICON[m3.cut || ""] || "x" }),
          m3.cutBy && !m3.compact && /* @__PURE__ */ a3(Avatar, { p: m3.cutBy, state: "ender" })
        ] })
      ], m3.span ? /* @__PURE__ */ a3("span", { class: "dg-l dg-span", children: m3.span }) : null);
    }
    return wire2("none", null);
  }
  function DiagramEl({ m: m3 }) {
    const c3 = !!m3.compact, n2 = m3.names;
    const kids = [
      /* @__PURE__ */ a3("span", { class: "dg-node dg-person", children: [
        /* @__PURE__ */ a3("span", { class: "dg-g", children: m3.by ? /* @__PURE__ */ a3(Avatar, { p: m3.by }) : /* @__PURE__ */ a3("span", { class: "av is-open" }) }),
        c3 ? null : n2 ? /* @__PURE__ */ a3("span", { class: "dg-l", children: n2.person }) : m3.by ? /* @__PURE__ */ a3("span", { class: "dg-l", "data-x": "1", children: isMe(m3.by) ? "you" : clean(m3.by) }) : null
      ] }),
      /* @__PURE__ */ a3(LinkWire, { used: m3.used, name: n2 ? n2.link : void 0 }),
      /* @__PURE__ */ a3("span", { class: "dg-node dg-agent" + (m3.idle ? " is-idle" : ""), children: [
        /* @__PURE__ */ a3("span", { class: "dg-g", children: /* @__PURE__ */ a3(Bot, { fetched: m3.fetched }) }),
        !c3 && /* @__PURE__ */ a3("span", { class: "dg-l", children: [
          "agent",
          m3.agentNote && /* @__PURE__ */ a3("span", { class: "dg-note", "data-x": "1", children: m3.agentNote })
        ] })
      ] }),
      // a link in a row or on its own view ends at the agent: whose it is and whether an agent has used it
      !m3.short && /* @__PURE__ */ a3(AccWire, { m: m3, labels: !c3 }),
      !m3.short && /* @__PURE__ */ a3(TargetNode, { t: m3.target, compact: c3, name: n2 && n2.target })
    ];
    if (c3) return /* @__PURE__ */ a3("span", { class: "dg dg-s", "aria-hidden": "true", children: kids });
    if (m3.plain) return /* @__PURE__ */ a3("div", { class: "dg", "aria-hidden": "true", children: kids });
    return /* @__PURE__ */ a3("div", { class: "dg-box", children: /* @__PURE__ */ a3("div", { class: "dg" + (m3.short ? " dg-short" : ""), role: "img", "aria-label": (m3.say || []).join(" "), id: "dg-" + m3.id, children: kids }) });
  }
  var Words = ({ say: say2 }) => /* @__PURE__ */ a3("div", { class: "words", children: say2.map((t3) => /* @__PURE__ */ a3("p", { children: t3 })) });
  function EntBlock({ e: e3 }) {
    const max = parseMax(e3);
    const names = e3.namespaces.includes("*") ? ["any"] : e3.namespaces;
    const q = Math.max(1, e3.quorum || 1);
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("span", { class: "ent-top", children: [
        /* @__PURE__ */ a3("span", { class: "row-what", children: /* @__PURE__ */ a3("span", { class: "ent-name", "data-x": "1", children: clean(e3.name) }) }),
        /* @__PURE__ */ a3("span", { class: "ent-max", children: [
          /* @__PURE__ */ a3(Ring, {}),
          /* @__PURE__ */ a3("span", { children: [
            "if approved: up to ",
            /* @__PURE__ */ a3("b", { "data-x": "1", children: max ? dur(max) : e3.max_ttl })
          ] })
        ] })
      ] }),
      /* @__PURE__ */ a3("span", { class: "ent-desc", "data-x": "1", children: e3.description || "" }),
      /* @__PURE__ */ a3("span", { class: "ent-facts", children: [
        /* @__PURE__ */ a3("span", { class: "ent-fact", children: [
          /* @__PURE__ */ a3(Grid, { wide: e3.cluster_wide, form: "bare" }),
          /* @__PURE__ */ a3("span", { "data-x": "1", children: e3.cluster_wide ? "whole cluster" : names.map(clean).join(", ") })
        ] }),
        /* @__PURE__ */ a3(MarksSmall, { marks: e3.marks }),
        q > 1 ? /* @__PURE__ */ a3("span", { class: "ent-fact ent-q", children: [
          /* @__PURE__ */ a3("span", { class: "gate", "aria-hidden": "true", children: Array.from({ length: q }, (_3, i3) => /* @__PURE__ */ a3(OpenSlot, { mine: i3 === 0, text: i3 === 0 ? initialOf(me().person) : void 0 })) }),
          /* @__PURE__ */ a3("b", { children: `${q} approvals` })
        ] }) : /* @__PURE__ */ a3(Sr, { children: " needs 1 approval" })
      ] })
    ] });
  }

  // src/dock.tsx
  var DOWN = {
    offline: ["Offline", "This device is offline."],
    server: ["No server", "The server is not reachable."],
    storage: ["No storage", "Storage (OpenBao) is not available."],
    other: ["Old data", "The lists could not be updated."]
  };
  function hasBar() {
    if (S2.view === "now" || S2.view === "give") return true;
    if (S2.view !== "request") return false;
    const x3 = shown();
    if (!x3) return false;
    if (x3.r) return kind(x3.r) !== "past" || !!ui(x3.r.id).result || mineLink(x3.l);
    return x3.stage === "ready" || mineLink(x3.l);
  }
  var navAtBottom = () => {
    const nav = document.getElementById("nav");
    return !!nav && nav.offsetParent !== null && getComputedStyle(nav).bottom === "0px";
  };
  var dockPlace = () => S2.phase !== "app" ? "free" : hasBar() ? "bar" : navAtBottom() ? "nav" : "free";
  function ToastEl({ t: t3 }) {
    return /* @__PURE__ */ a3("div", { class: "toast" + (t3.err ? " is-err" : "") + (t3.go ? " has-act" : "") + (t3.leaving ? " is-leaving" : ""), children: [
      /* @__PURE__ */ a3("p", { children: t3.text }),
      t3.go && /* @__PURE__ */ a3("a", { class: "btn", href: t3.go, onClick: () => {
        S2.toasts = S2.toasts.filter((x3) => x3 !== t3);
        emit();
      }, children: t3.label }),
      (t3.err || t3.go) && /* @__PURE__ */ a3(Btn, { "aria-label": t3.err ? void 0 : "Close this message", onClick: () => leaveToast(t3), children: t3.err ? "OK" : "✕" })
    ] });
  }
  function Condition() {
    const x3 = S2.stale;
    if (!x3) return null;
    const down = x3.down || "other";
    return /* @__PURE__ */ a3("div", { class: "toast cond", children: [
      /* @__PURE__ */ a3("p", { children: [
        /* @__PURE__ */ a3("strong", { children: [
          DOWN[down][1],
          " "
        ] }),
        S2.lastOk ? /* @__PURE__ */ a3($, { children: [
          "You see data from ",
          /* @__PURE__ */ a3(Ago, { t: S2.lastOk }),
          ". "
        ] }) : "No data is loaded yet. ",
        down === "storage" ? "Approving, denying and revoking will fail until it is back." : "Nothing can be approved, denied or revoked until it is back.",
        " Active access keeps running. vibegrant tries again by itself."
      ] }),
      /* @__PURE__ */ a3(Btn, { onClick: () => refresh({ manual: true }), children: "Try now" })
    ] });
  }
  function Dock({ at: at3 }) {
    if (dockPlace() !== at3) return null;
    return /* @__PURE__ */ a3("div", { id: "dock", class: "dock" + (at3 === "free" ? " is-free" : ""), children: [
      /* @__PURE__ */ a3("div", { id: "alerts", role: "alert", children: [
        S2.toasts.filter((t3) => t3.err).map((t3) => /* @__PURE__ */ a3(ToastEl, { t: t3 }, t3.id)),
        /* @__PURE__ */ a3(Condition, {})
      ] }),
      /* @__PURE__ */ a3("div", { id: "toasts", role: "status", "aria-live": "polite", children: S2.toasts.filter((t3) => !t3.err).map((t3) => /* @__PURE__ */ a3(ToastEl, { t: t3 }, t3.id)) })
    ] });
  }
  function Bar({ home, side, children }) {
    return /* @__PURE__ */ a3("div", { class: "bar" + (home ? " bar-home" : ""), children: [
      children,
      !side && /* @__PURE__ */ a3(Dock, { at: "bar" })
    ] });
  }
  function measure() {
    const css = document.documentElement.style;
    const bars = [...document.querySelectorAll(".view:not([hidden]):not(.is-side) .bar")].filter((n2) => n2.offsetParent !== null);
    const set = (name, px) => {
      const v3 = `${Math.round(px)}px`;
      if (css.getPropertyValue(name) !== v3) css.setProperty(name, v3);
    };
    set("--bar-h", bars.length ? bars[bars.length - 1].getBoundingClientRect().height : 0);
    const cond = document.querySelector(".cond");
    set("--cond-h", cond ? cond.getBoundingClientRect().height + 8 : 0);
  }

  // src/say.ts
  var whose = (l3) => !l3 ? "a link" : mineLink(l3) ? "your link" : `${clean(l3.created_by)}’s link`;
  var risk = (m3, none) => m3.length ? `Your administrator marked it: ${m3.map((x3) => `${clean(x3)} ${markMeans(x3)}`).join("; ")}.` : none;
  function endText(r3) {
    const key = pastKey(r3);
    const by = (p3) => p3 ? who(clean(p3)) : "a person";
    const started = r3.approval_times[r3.approvals.length - 1];
    const ran = r3.revoked_at && started ? shortDur(Math.max(0, r3.revoked_at - started)) : "";
    return key === "denied" ? r3.denied_reason === "link_revoked" ? `Refused because ${by(r3.denied_by)} closed its link. No access was given.` : `By ${by(r3.denied_by)}. No access was given.` : key === "revoked" ? `By ${by(r3.revoked_by)}${r3.revoked_at ? ` at ${at2(r3.revoked_at)}` : ""}${ran ? `, after ${ran}` : ""}. The agent has lost this access.` : key === "revoking" ? `By ${by(r3.revoked_by)}. The agent is already cut off. vibegrant is still cleaning up.` : key === "expired" ? `At ${at2(r3.expires)}. It ran its full ${dur(spanOf(r3))}.` : `At ${at2(r3.created + 3600)}. Nobody decided within 1 hour. No access was given.`;
  }
  function reqSay(r3, kind2, sel) {
    const l3 = linkOf(r3.link);
    const m3 = r3.marks || [];
    const got = r3.approvals, need = Math.max(r3.quorum || 1, got.length), open = need - got.length;
    const rest = restOf(r3), others = rest.length ? orList(rest) : "another person";
    const names = got.map((p3) => who(clean(p3))).join(", ");
    const what = `${clean(r3.entitlement)}, ${whereText(r3)}`;
    const out = [
      `An agent that has ${whose(l3)} asked at ${at2(r3.created)}.${l3 && l3.max_requests > 1 ? ` Agents used this link ${l3.used} of ${l3.max_requests} times.` : ""}`,
      kind2 === "live" ? `It has ${what} until ${at2(r3.expires)}.${askedMore(r3) ? ` It asked for ${durWords(askedMore(r3))}; ${durWords(r3.ttl_seconds)} was approved.` : ""}` : kind2 === "past" ? !r3.expires ? `It asked for ${what}, for ${durWords(askedMore(r3) || r3.ttl_seconds)}.` : askedMore(r3) ? `It asked for ${what}, for ${durWords(askedMore(r3))}. A shorter time was approved: ${durWords(r3.ttl_seconds)}.` : `It asked for ${what}. Access was approved for ${durWords(r3.ttl_seconds)}.` : `It asks for ${what}, for ${durWords(askedMore(r3) || r3.ttl_seconds)}.${askedMore(r3) ? ` Another approver shortened it to ${durWords(r3.ttl_seconds)}.` : ""}${sel && sel < r3.ttl_seconds ? ` You chose ${durWords(sel)}.` : ""}`,
      `${period(r3.description || "This kind of access is no longer in the catalogue")}${r3.permissions ? ` Allows: ${period(r3.permissions)}` : ""}`,
      risk(m3, "Your administrator set no marks on this kind of access.")
    ];
    if (kind2 === "ask") out.push(`Needs ${need === 1 ? "1 approval" : `${need} approvals`}.${got.length ? ` Approved by ${names}.` : ""}${open > 1 ? ` Open: yours and ${open - 1 === 1 ? "1 more" : `${open - 1} more`}, from ${others}. Access starts after the last approval.` : " Open: yours. Access starts at once when you approve."}`);
    else if (kind2 === "mine") out.push(`Needs ${need} approvals. Approved by ${names}. Open: ${open === 1 ? "1 approval" : `${open} approvals`}, from ${others}. No access yet.`);
    else if (got.length) out.push(`Approved by ${names}.`);
    if (kind2 === "live") out.push(`Live. ${r3.delivered ? "The agent has fetched its access." : "The agent has not fetched its access yet."}${cutShort(r3) ? ` It runs ${dur(spanOf(r3))}, not the ${dur(r3.ttl_seconds)} approved: OpenBao allows no longer.` : ""}`);
    if (kind2 === "past") out.push(`${pastWord(r3)}. ${endText(r3)}${r3.expires ? r3.delivered ? " The agent had fetched its access." : " The agent never fetched its access." : ""}`);
    return out;
  }
  function linkSay(l3) {
    const names = l3.entitlements.map(clean).join(", ");
    const left = Math.max(0, l3.max_requests - l3.used);
    const out = [`${mineLink(l3) ? "Your link" : `${clean(l3.created_by)}’s link`} for ${names}, made at ${at2(l3.created)}.`];
    if (isOpen(l3)) {
      out.push(l3.used ? `Agents asked through it ${timesWord(l3.used)}. An agent can ask ${moreTimes(left)}, until ${at2(l3.expires)}.` : `No agent has used it yet. An agent can ask ${timesWord(left)}, until ${at2(l3.expires)}. This view changes by itself when one asks.`);
      if (mineLink(l3)) out.push(S2.issued.has(l3.id) ? "Copy the link now and give it to your agent. vibegrant shows it only here, this one time. After you leave this page it cannot be shown again; the link itself keeps working." : "The link itself was shown one time and cannot be shown again. It still works for the agent that has it. If your agent does not have it, make a new link and close this one.");
    } else {
      const word = linkWord(l3);
      out.push(word === "Closed" ? `Closed${l3.revoked_by ? ` by ${who(clean(l3.revoked_by))}` : ""}${l3.revoked_at ? `, ${at2(l3.revoked_at)}` : ""}, before its end (${at2(l3.expires)}).${l3.revoked_by ? "" : " Who closed it is not recorded."}` : word === "Used up" ? `Used up: agents asked ${timesWord(l3.used)}, as often as it allowed.` : `Expired at ${at2(l3.expires)}. Agents asked ${timesWord(l3.used)} of ${l3.max_requests}.`);
    }
    out.push(`Each access can last: ${l3.entitlements.map((n2) => `${clean(n2)} ${durOfMax(entOf(n2))}`).join("; ")}.`);
    out.push(risk(linkMarks(l3), "Your administrator set no marks on these kinds of access."));
    return out;
  }
  function endOf(r3, time = clock) {
    const key = pastKey(r3);
    return {
      p: enderOf(r3),
      when: key === "revoked" || key === "revoking" ? r3.revoked_at ? time(r3.revoked_at) : "" : key === "expired" ? time(r3.expires) : key === "lapsed" ? time(r3.created + 3600) : r3.denied_at ? time(r3.denied_at) : ""
    };
  }
  function rowLabel(r3, kind2) {
    const what = `${clean(r3.entitlement)}, ${whereText(r3)}`;
    if (kind2 === "live") return `Live: ${what}, until ${clock(r3.expires)}, ${riskWords(r3.marks)}, ${r3.delivered ? "fetched by the agent" : "not fetched yet"}. Open`;
    if (kind2 === "past") {
      const { p: p3, when } = endOf(r3);
      return `${pastWord(r3)}: ${what}, ${r3.expires ? "approved" : "asked"} for ${durWords(r3.ttl_seconds)}${p3 ? `, by ${who(clean(p3))}` : ""}${when ? `, ${when}` : `, asked ${agoText(r3.created)}`}. Open`;
    }
    const got = r3.approvals.length, need = Math.max(r3.quorum || 1, got);
    const l3 = linkOf(r3.link), rest = kind2 === "mine" ? restOf(r3) : [];
    return `${what}, for ${durWords(r3.ttl_seconds)}, ${riskWords(r3.marks)}${needsMany(r3) ? `, ${got} of ${need} approvals` : ""}${kind2 === "mine" ? `, you approved${rest.length ? `, waiting for ${orList(rest)}` : ""}` : ""}${l3 ? mineLink(l3) ? ", asked through your link" : `, asked through ${clean(l3.created_by)}’s link` : ""}. Open`;
  }
  function linkRowLabel(l3, open) {
    const names = l3.entitlements.map(clean).join(", ");
    const own = mineLink(l3) ? "your link" : `made by ${clean(l3.created_by)}`;
    if (!open) return `${linkWord(l3)}: link for ${names}, ${own}, made ${agoText(l3.created)}. Open`;
    const left = Math.max(0, l3.max_requests - l3.used);
    return `Link for ${names}, ${own}, ${l3.used ? `an agent can ask ${moreTimes(left)}` : "no agent has asked yet"}, agents can ask until ${clock(l3.expires)}, ${riskWords(linkMarks(l3))}. Open`;
  }

  // src/rows.tsx
  function slotsOf(r3, kind2) {
    const got = r3.approvals, need = Math.max(r3.quorum || 1, got.length), rest = restOf(r3);
    return Array.from({ length: need }, (_3, i3) => i3 < got.length ? { p: got[i3] } : { open: true, mine: kind2 === "ask" && i3 === got.length, can: rest });
  }
  function ranText(r3) {
    const ran = ranOf(r3);
    return ran === null ? "no access" : `ran ${ran >= spanOf(r3) ? dur(spanOf(r3)) : ran < 60 ? "< 1 min" : shortDur(ran)}`;
  }
  function reqDiagram(r3, kind2, compact, sel = 0) {
    const l3 = S2.links.find((x3) => x3.id === r3.link), u3 = ui(r3.id), past = kind2 === "past";
    const age = !compact && u3.slot ? ageOf(u3.slot.at, 600) : null;
    return {
      compact,
      id: r3.id,
      say: compact ? [] : reqSay(r3, kind2, sel),
      by: l3 ? l3.created_by : null,
      used: true,
      fetched: !!r3.delivered && !past,
      access: kind2 === "live" ? "live" : past ? "cut" : "gate",
      slots: slotsOf(r3, kind2),
      fresh: age !== null && u3.slot ? { from: u3.slot.from, age } : null,
      cut: past ? pastKey(r3) : null,
      cutBy: past ? enderOf(r3) : null,
      span: past ? ranText(r3) : "",
      // one or two words where the picture alone would be guessed: has the agent picked its access up; who else can approve
      agentNote: compact ? "" : kind2 === "live" ? r3.delivered ? "has access" : "not picked up" : past && r3.expires ? r3.delivered ? "had access" : "never used" : "",
      gateNote: compact || past || kind2 === "live" ? "" : r3.approvals.length + 1 < Math.max(r3.quorum || 1, r3.approvals.length) || kind2 === "mine" ? restOf(r3).length ? (kind2 === "ask" ? "you + " : "") + orList(restOf(r3)) : "" : "",
      target: { wide: isWide(r3), names: isWide(r3) ? [] : [r3.namespace], idle: past }
    };
  }
  var linkDiagram = (l3, compact) => ({
    compact,
    id: l3.id,
    say: compact ? [] : linkSay(l3),
    short: true,
    by: l3.created_by,
    used: l3.used > 0,
    idle: !l3.used,
    access: "none",
    slots: [],
    target: { wide: false, names: [], idle: true }
  });
  function ReqRow({ r: r3, plain }) {
    const kind2 = kind(r3), u3 = ui(r3.id);
    const name = /* @__PURE__ */ a3("span", { class: "row-name" + nb(r3.entitlement), id: plain ? void 0 : "t-" + r3.id, "data-x": "1", children: clean(r3.entitlement) });
    const chev = /* @__PURE__ */ a3(Icon, { name: "chev", class: "row-chev" });
    const dg = /* @__PURE__ */ a3(DiagramEl, { m: reqDiagram(r3, kind2, true) });
    if (kind2 === "past") {
      const { p: p3, when } = endOf(r3, plain ? at2 : clock);
      return /* @__PURE__ */ a3("a", { class: "row row-past", href: "#r=" + r3.id, "aria-label": rowLabel(r3, kind2), "data-k": "row", children: [
        /* @__PURE__ */ a3("span", { class: "row-what", children: [
          /* @__PURE__ */ a3(Stamp, { s: pastKey(r3), word: pastWord(r3), age: freshAge(u3, r3.status), pending: !!r3._opt }),
          " ",
          name
        ] }),
        /* @__PURE__ */ a3("span", { class: "row-ago", "data-x": "1", children: [
          p3 && /* @__PURE__ */ a3(Avatar, { p: p3 }),
          p3 && /* @__PURE__ */ a3("span", { class: "row-by", children: isMe(p3) ? "you" : clean(p3) }),
          when || (plain ? at2(r3.created) : clock(r3.created))
        ] }),
        /* @__PURE__ */ a3("span", { class: "row-dg", children: [
          dg,
          /* @__PURE__ */ a3("span", { class: "row-ago", children: ranText(r3) })
        ] }),
        chev
      ] });
    }
    return /* @__PURE__ */ a3("a", { class: "row", href: "#r=" + r3.id, "aria-label": rowLabel(r3, kind2), "data-k": "row", children: [
      /* @__PURE__ */ a3("span", { class: "row-what", children: [
        name,
        " ",
        /* @__PURE__ */ a3(MarksSmall, { marks: r3.marks, bare: true })
      ] }),
      kind2 === "live" ? /* @__PURE__ */ a3("span", { class: "row-time", children: [
        /* @__PURE__ */ a3(Ring, { until: r3.expires, total: spanOf(r3) }),
        /* @__PURE__ */ a3(Left, { until: r3.expires }),
        /* @__PURE__ */ a3("span", { class: "row-unit", children: "left" })
      ] }) : /* @__PURE__ */ a3("span", { class: "row-time", children: [
        /* @__PURE__ */ a3(Ring, {}),
        /* @__PURE__ */ a3("span", { "data-x": "1", children: dur(r3.ttl_seconds) })
      ] }),
      /* @__PURE__ */ a3("span", { class: "row-dg", children: [
        dg,
        kind2 !== "live" && /* @__PURE__ */ a3("span", { class: "row-ago", "data-x": "1", children: /* @__PURE__ */ a3(Ago, { t: r3.created }) })
      ] }),
      kind2 === "ask" ? /* @__PURE__ */ a3("span", { class: "row-go", children: [
        "Decide",
        /* @__PURE__ */ a3(Icon, { name: "chev" })
      ] }) : chev
    ] });
  }
  function LinkRow({ l: l3 }) {
    const open = isOpen(l3), names = l3.entitlements.map(clean).join(", ");
    const name = /* @__PURE__ */ a3("span", { class: "row-name", id: open ? "lt-" + l3.id : void 0, children: [
      /* @__PURE__ */ a3(Icon, { name: "link" }),
      /* @__PURE__ */ a3("span", { "data-x": "1", children: names })
    ] });
    const chev = /* @__PURE__ */ a3(Icon, { name: "chev", class: "row-chev" });
    if (!open) {
      return /* @__PURE__ */ a3("a", { class: "row row-past row-link", href: "#l=" + l3.id, "aria-label": linkRowLabel(l3, false), "data-k": "row", children: [
        /* @__PURE__ */ a3("span", { class: "row-what", children: [
          /* @__PURE__ */ a3(Stamp, { s: linkWord(l3) === "Closed" ? "closed" : "expired", word: linkWord(l3), pending: !!l3._opt }),
          " ",
          name
        ] }),
        /* @__PURE__ */ a3("span", { class: "row-ago", "data-x": "1", children: [
          l3.revoked_by && /* @__PURE__ */ a3(Avatar, { p: l3.revoked_by }),
          l3.revoked_by && /* @__PURE__ */ a3("span", { class: "row-by", children: isMe(l3.revoked_by) ? "you" : clean(l3.revoked_by) }),
          l3.revoked_at ? clock(l3.revoked_at) : /* @__PURE__ */ a3(Ago, { t: l3.created })
        ] }),
        /* @__PURE__ */ a3("span", { class: "row-dg", children: [
          /* @__PURE__ */ a3(DiagramEl, { m: linkDiagram(l3, true) }),
          /* @__PURE__ */ a3(Asks, { l: l3 })
        ] }),
        chev
      ] });
    }
    return /* @__PURE__ */ a3("a", { class: "row row-link", href: (mineLink(l3) ? "#a=" : "#l=") + l3.id, "aria-label": linkRowLabel(l3, true), "data-k": "row", children: [
      /* @__PURE__ */ a3("span", { class: "row-what", children: [
        name,
        " ",
        /* @__PURE__ */ a3(MarksSmall, { marks: linkMarks(l3), bare: true })
      ] }),
      /* @__PURE__ */ a3("span", { class: "row-time", children: [
        /* @__PURE__ */ a3("span", { class: "row-unit", children: "until" }),
        /* @__PURE__ */ a3("span", { "data-x": "1", children: clock(l3.expires) })
      ] }),
      /* @__PURE__ */ a3("span", { class: "row-dg", children: [
        /* @__PURE__ */ a3(DiagramEl, { m: linkDiagram(l3, true) }),
        /* @__PURE__ */ a3(Asks, { l: l3 })
      ] }),
      chev
    ] });
  }
  function ReqList({ id, items }) {
    const cur = shownId();
    return /* @__PURE__ */ a3("div", { id, class: "stack stack-rows", children: items.map((r3) => /* @__PURE__ */ a3("article", { class: "slip" + (cur === r3.id ? " is-current" : ""), id: "r-" + r3.id, "aria-labelledby": "t-" + r3.id, "data-id": r3.id, "data-form": "row", "data-level": kind(r3) === "past" ? void 0 : riskOf(r3.marks), children: /* @__PURE__ */ a3(ReqRow, { r: r3 }) }, r3.id)) });
  }
  function LinkList({ id, items }) {
    const cur = shownId();
    return /* @__PURE__ */ a3("div", { id, class: "stack stack-rows", children: items.map((l3) => /* @__PURE__ */ a3("article", { class: "slip" + (cur === l3.id ? " is-current" : ""), id: "l-" + l3.id, "data-id": l3.id, "data-form": "row", children: /* @__PURE__ */ a3(LinkRow, { l: l3 }) }, l3.id)) });
  }

  // src/home.tsx
  var slips = () => [...document.querySelectorAll("article.slip[data-id]")];
  var Moves = class extends x {
    getSnapshotBeforeUpdate() {
      if (S2.firstPaint) return null;
      const snap = { order: slips().map((n2) => n2.parentElement.id + n2.dataset.id).join(), at: /* @__PURE__ */ new Map(), anchor: null, top: 0 };
      const held = document.activeElement?.closest(".slip") || null;
      for (const n2 of slips()) {
        const b = n2.getBoundingClientRect();
        if (!b.width) continue;
        snap.at.set(n2.dataset.id, b);
        if (n2 === held || snap.anchor !== held && b.bottom > 60 && b.top < window.innerHeight && (!snap.anchor || b.top < snap.top)) {
          snap.anchor = n2;
          snap.top = b.top;
        }
      }
      return snap;
    }
    componentDidUpdate(_p, _s, snap) {
      if (!snap || snap.order === slips().map((n2) => n2.parentElement.id + n2.dataset.id).join()) return;
      if (snap.anchor && snap.anchor.isConnected) {
        const delta = snap.anchor.getBoundingClientRect().top - snap.top;
        if (Math.abs(delta) > 1) window.scrollBy(0, delta);
      }
      if (calm() || document.hidden || typeof Element.prototype.animate !== "function") return;
      const easing = "cubic-bezier(.2,.7,.2,1)";
      for (const n2 of slips()) {
        const a4 = snap.at.get(n2.dataset.id), b = n2.getBoundingClientRect();
        if (!b.width) continue;
        if (!a4) {
          n2.animate([{ opacity: 0, transform: "translateY(10px)" }, { opacity: 1, transform: "none" }], { duration: 220, easing });
          continue;
        }
        let dx = a4.left - b.left, dy = a4.top - b.top;
        if (Math.abs(dx) < 2 && Math.abs(dy) < 2) continue;
        const far = Math.hypot(dx, dy) > 260;
        if (far) {
          const k2 = 120 / Math.hypot(dx, dy);
          dx *= k2;
          dy *= k2;
        }
        n2.animate([{ transform: `translate(${dx}px, ${dy}px)`, opacity: far ? 0.2 : 1 }, { transform: "none", opacity: 1 }], { duration: far ? 240 : 200, easing });
      }
    }
    render() {
      return this.props.children;
    }
  };
  function Scope({ id }) {
    const kinds = me().entitlements.map((e3) => clean(e3.name));
    return /* @__PURE__ */ a3("p", { class: "scope-line", id, hidden: !S2.loaded, children: [
      /* @__PURE__ */ a3(Icon, { name: "filter" }),
      kinds.length ? /* @__PURE__ */ a3("span", { children: [
        "you approve: ",
        /* @__PURE__ */ a3("span", { "data-x": "1", children: kinds.join(", ") })
      ] }) : "You may not approve any kind of access.",
      /* @__PURE__ */ a3(Sr, { children: " Requests for other kinds of access are not shown to you." })
    ] });
  }
  var onIOS = () => /iPad|iPhone|iPod/.test(navigator.userAgent) || /Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1;
  var standalone = () => window.matchMedia("(display-mode: standalone)").matches || navigator.standalone === true;
  var DONE = { install: "On your Home Screen", push: "Notifications are on for this device", first: "Link made for your agent" };
  var SKIP = { install: "Home Screen: skipped", push: "Notifications: skipped", first: "First access: skipped" };
  var pushOff = () => S2.push.state === "off" || S2.push.state === "unknown";
  function inUse() {
    const L2 = S2.lists;
    return L2.need.length + L2.mine.length + L2.live.length + L2.ready.length > 0;
  }
  var notifyOnTop = () => S2.loaded && pushOff() && !(onIOS() && !standalone()) && !stepsState().push && inUse();
  function Notify({ link }) {
    const p3 = S2.push;
    const turnOn = async () => {
      await togglePush();
      if (S2.push.state === "on") {
        toast("Notifications are on for this device.");
        emit();
      }
    };
    if (link ? !(S2.loaded && pushOff() && !(onIOS() && !standalone())) || isWide2() : !notifyOnTop()) return null;
    return /* @__PURE__ */ a3("section", { id: "notify", class: link ? "notify notify-link" : "notify", "aria-labelledby": "notify-h", children: [
      /* @__PURE__ */ a3(Icon, { name: "bell-off" }),
      /* @__PURE__ */ a3("div", { class: "notify-t", children: [
        /* @__PURE__ */ a3("h2", { id: "notify-h", children: "Notifications off" }),
        /* @__PURE__ */ a3("p", { class: "notify-sub", children: "you miss requests" }),
        p3.note && p3.note.kind === "err" && /* @__PURE__ */ a3("p", { class: "fail-line", role: "alert", children: `${p3.note.lead} ${p3.note.text}` })
      ] }),
      /* @__PURE__ */ a3("div", { class: "notify-go", children: [
        /* @__PURE__ */ a3(Btn, { class: link ? "" : "primary", busy: p3.busy, onClick: turnOn, "aria-describedby": "notify-what", "data-k": "notify-on", children: "Turn on" }),
        /* @__PURE__ */ a3(Btn, { class: "quiet", "aria-label": "Not now", onClick: () => {
          saveSteps({ ...stepsState(), push: "skipped" });
          emit();
        }, "data-k": "notify-skip", children: /* @__PURE__ */ a3(Icon, { name: "x" }) }),
        /* @__PURE__ */ a3(Sr, { children: /* @__PURE__ */ a3("span", { id: "notify-what", children: "Without notifications you see a request only while vibegrant is open." }) })
      ] })
    ] });
  }
  function Steps() {
    const st = stepsState(), p3 = S2.push;
    const hide = !S2.loaded || !!st.done || p3.state === "checking";
    const needInstall = onIOS() && !standalone();
    const items = [];
    if (onIOS()) items.push({ k: "install", done: !needInstall, title: "Add vibegrant to your Home Screen", text: "In Safari press Share, then “Add to Home Screen”. Open vibegrant from there: on an iPhone or iPad notifications work only that way." });
    if (!notifyOnTop()) items.push({
      k: "push",
      done: p3.state === "on",
      title: "Turn on notifications",
      text: needInstall ? "Possible after the step above." : p3.state === "blocked" ? PUSH_TEXT.blocked : p3.state === "unsupported" ? "Not possible in this browser. Keep vibegrant open to see when an agent asks." : "Without them you miss requests.",
      go: !needInstall && (p3.state === "off" || p3.state === "unknown") ? "Turn on" : null,
      act: togglePush,
      note: p3.note && p3.note.kind === "err" ? `${p3.note.lead} ${p3.note.text}` : ""
    });
    items.push({ k: "first", done: !!st.made || S2.links.some(mineLink), title: "Make a link for your agent (button below)", text: "" });
    const open = hide ? [] : items.filter((i3) => !i3.done && !st[i3.k]);
    const ready = !hide && !open.length && S2.stepsSeen && !notifyOnTop();
    useFocusKept("steps", "#h-now");
    d2(() => {
      if (hide) return;
      if (open.length) S2.stepsSeen = true;
      else if (!ready) saveSteps({ ...st, done: true });
      else if (document.activeElement === document.body) document.querySelector('#steps [data-k="ack"]')?.focus({ preventScroll: true });
    });
    const doneLine = (i3) => /* @__PURE__ */ a3("li", { class: "is-done", children: [
      /* @__PURE__ */ a3(Icon, { name: i3.done ? "check" : "x" }),
      /* @__PURE__ */ a3("span", { class: "steps-t", children: i3.done ? DONE[i3.k] : SKIP[i3.k] })
    ] });
    const folded = false, total = items.length + (st.fresh ? 1 : 0);
    const doneCount = total - open.length;
    return /* @__PURE__ */ a3("section", { id: "steps", class: "steps", "aria-labelledby": "steps-h", hidden: hide || !open.length && !ready, children: [
      ready && /* @__PURE__ */ a3($, { children: [
        /* @__PURE__ */ a3("h2", { class: "sec-h", id: "steps-h", children: "You are ready" }),
        /* @__PURE__ */ a3("ol", { class: "steps-list", children: items.map(doneLine) }),
        /* @__PURE__ */ a3("div", { class: "steps-go", children: /* @__PURE__ */ a3(Btn, { onClick: () => {
          S2.stepsSeen = false;
          saveSteps({ ...stepsState(), done: true });
          emit();
          document.getElementById("h-now")?.focus({ preventScroll: true });
        }, "data-k": "ack", children: "OK" }) })
      ] }),
      open.length > 0 && /* @__PURE__ */ a3($, { children: [
        /* @__PURE__ */ a3("h2", { class: "sec-h", id: "steps-h", children: [
          "Get ready",
          /* @__PURE__ */ a3("span", { class: "sec-n", children: `${doneCount} of ${total} done` })
        ] }),
        folded ? /* @__PURE__ */ a3("div", { class: "steps-go", children: /* @__PURE__ */ a3(Btn, { "aria-expanded": "false", onClick: () => {
          S2.stepsOpen = true;
          emit();
        }, "data-k": "open", children: open.length === 1 ? "Show the 1 step left" : `Show the ${open.length} steps left` }) }) : /* @__PURE__ */ a3("ol", { class: "steps-list", children: [
          st.fresh && /* @__PURE__ */ a3("li", { class: "is-done", children: [
            /* @__PURE__ */ a3(Icon, { name: "check" }),
            /* @__PURE__ */ a3("span", { class: "steps-t", children: "Passkey created" })
          ] }),
          items.filter((i3) => i3.done || st[i3.k]).map((i3) => i3.done || st.fresh ? doneLine(i3) : null),
          items.filter((i3) => !(i3.done || st[i3.k])).map((i3) => /* @__PURE__ */ a3("li", { children: [
            /* @__PURE__ */ a3("span", { class: "steps-mark", "aria-hidden": "true", children: String(doneCount + 1 + open.indexOf(i3)) }),
            /* @__PURE__ */ a3("span", { class: "steps-t", children: [
              /* @__PURE__ */ a3("b", { children: i3.title }),
              i3.text && /* @__PURE__ */ a3("span", { class: "sub", children: i3.text }),
              i3.note && /* @__PURE__ */ a3("span", { class: "fail-line", role: "alert", children: i3.note })
            ] }),
            /* @__PURE__ */ a3("span", { class: "steps-go", children: [
              i3.go && /* @__PURE__ */ a3(Btn, { class: "primary", busy: i3.k === "push" ? p3.busy : S2.making?.from === "home", onClick: i3.act, "data-k": "go-" + i3.k, children: i3.go }),
              /* @__PURE__ */ a3(Btn, { class: "quiet", "aria-label": `Skip: ${i3.title}`, onClick: () => {
                saveSteps({ ...stepsState(), [i3.k]: "skipped" });
                emit();
              }, "data-k": "skip-" + i3.k, children: "Skip" })
            ] })
          ] }, i3.k))
        ] })
      ] })
    ] });
  }
  var MAKING = { prepare: "Preparing", passkey: "Waiting for your passkey", send: "Creating the link" };
  function useMaking(from) {
    const phase = S2.making && S2.making.from === from ? S2.making.phase : null;
    return {
      busy: !!phase,
      label: phase ? MAKING[phase] : null,
      note: (id) => /* @__PURE__ */ a3(NoteBox, { id, note: S2.makeNote && S2.makeNote.from === from ? S2.makeNote.note : null, children: phase === "passkey" && [/* @__PURE__ */ a3("p", { children: "Your device asks for your fingerprint, face or PIN." }), /* @__PURE__ */ a3(Btn, { onClick: cancelCeremony, children: "Cancel" })] })
    };
  }
  function Home({ side }) {
    const L2 = S2.lists, making = useMaking("home"), d3 = defaultSetup();
    const part = (id, h3, title, list, any) => /* @__PURE__ */ a3("section", { id, "aria-labelledby": h3, hidden: !any, children: [
      /* @__PURE__ */ a3("h2", { class: "sec-h", id: h3, children: title }),
      list
    ] });
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("h1", { class: "vtitle", id: "h-now", tabIndex: -1, children: "Home" }),
      /* @__PURE__ */ a3(Notify, {}),
      part("sec-need", "h-need", "Needs you", /* @__PURE__ */ a3(ReqList, { id: "list-need", items: L2.need }), L2.need.length > 0),
      part("sec-mine", "h-mine", "Waiting", /* @__PURE__ */ a3(ReqList, { id: "list-mine", items: L2.mine }), L2.mine.length > 0),
      part("sec-live", "h-live", "Live", /* @__PURE__ */ a3(ReqList, { id: "list-live", items: L2.live }), L2.live.length > 0),
      part("sec-run", "h-run", "Open links", /* @__PURE__ */ a3(LinkList, { id: "list-ready", items: L2.ready }), L2.ready.length > 0),
      /* @__PURE__ */ a3(Steps, {}),
      /* @__PURE__ */ a3("p", { class: "empty-line", id: "empty-now", hidden: !S2.loaded || L2.need.length + L2.mine.length + L2.live.length + L2.ready.length > 0, children: "Nothing waiting. Nothing live." }),
      /* @__PURE__ */ a3(Scope, { id: "scope-now" }),
      /* @__PURE__ */ a3(Bar, { home: true, side, children: [
        making.note("give-note"),
        /* @__PURE__ */ a3("div", { class: "give-box", children: [
          /* @__PURE__ */ a3("p", { class: "give-what", id: "give-what", children: [
            /* @__PURE__ */ a3(Sr, { children: "Makes a link for your agent. Through it the agent can ask for " }),
            d3.entitlements.length ? /* @__PURE__ */ a3($, { children: [
              /* @__PURE__ */ a3(Icon, { name: "link" }),
              /* @__PURE__ */ a3("b", { "data-x": "1", children: d3.entitlements.map(clean).join(", ") }),
              /* @__PURE__ */ a3("span", { class: "askn", children: [
                /* @__PURE__ */ a3("span", { class: "asks-signs", "aria-hidden": "true", children: Array.from({ length: d3.max_requests }, () => /* @__PURE__ */ a3("span", { children: /* @__PURE__ */ a3(Icon, { name: "agent" }) })) }),
                /* @__PURE__ */ a3("span", { class: "asks-n", children: [
                  "may ask ",
                  d3.max_requests,
                  "×"
                ] })
              ] }),
              /* @__PURE__ */ a3("span", { class: "give-t", children: [
                /* @__PURE__ */ a3(Icon, { name: "clock" }),
                "open ",
                dur(parseDur(d3.valid))
              ] })
            ] }) : /* @__PURE__ */ a3($, { children: [
              /* @__PURE__ */ a3(Icon, { name: "link" }),
              /* @__PURE__ */ a3("span", { children: "choose what the link offers" })
            ] })
          ] }),
          /* @__PURE__ */ a3("div", { class: "tk-go", children: [
            /* @__PURE__ */ a3(Btn, { id: "give-now", class: side || L2.need.length ? "" : "primary", busy: making.busy, off: making.busy, onClick: giveNow, "aria-describedby": "give-what", children: making.label || [/* @__PURE__ */ a3(Icon, { name: "link" }), /* @__PURE__ */ a3(Icon, { name: "arrow" }), /* @__PURE__ */ a3(Icon, { name: "robot" }), "New link"] }),
            /* @__PURE__ */ a3("a", { class: "btn", href: "#give", id: "give", "aria-label": "Another link: choose what it offers and its limits", children: [
              /* @__PURE__ */ a3(Icon, { name: "choose" }),
              "Choose"
            ] })
          ] })
        ] })
      ] })
    ] });
  }
  var NEWEST = 8;
  function byDay(items) {
    const out = [];
    for (const r3 of items) {
      const name = day(endedAt(r3)).trim() || "today";
      const last = out[out.length - 1];
      if (last && last[0] === name) last[1].push(r3);
      else out.push([name, [r3]]);
    }
    return out;
  }
  function History() {
    const L2 = S2.lists;
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("h1", { class: "vtitle", id: "h-history", tabIndex: -1, children: "History" }),
      byDay(S2.pastAll ? L2.past : L2.past.slice(0, NEWEST)).map(([name, items], i3) => /* @__PURE__ */ a3("section", { "aria-labelledby": "h-day-" + i3, children: [
        /* @__PURE__ */ a3("h2", { class: "sec-h sec-day", id: "h-day-" + i3, children: name.slice(0, 1).toUpperCase() + name.slice(1) }),
        /* @__PURE__ */ a3(ReqList, { id: i3 ? "list-past-" + i3 : "list-past", items })
      ] }, name)),
      /* @__PURE__ */ a3(Btn, { id: "past-more", class: "quiet", onClick: () => {
        S2.pastAll = !S2.pastAll;
        emit();
      }, hidden: L2.past.length <= NEWEST, children: S2.pastAll ? `Show the newest ${NEWEST}` : `Show all ${L2.past.length}` }),
      /* @__PURE__ */ a3("section", { id: "sec-unused", "aria-labelledby": "h-unused", hidden: !L2.unused.length, children: [
        /* @__PURE__ */ a3("h2", { class: "sec-h", id: "h-unused", children: "Links no agent used" }),
        /* @__PURE__ */ a3(LinkList, { id: "list-unused", items: L2.unused })
      ] }),
      /* @__PURE__ */ a3("p", { class: "empty-line", id: "empty-past", hidden: !S2.loaded || L2.past.length + L2.unused.length > 0, children: "Nothing has ended in the last 7 days." }),
      /* @__PURE__ */ a3(Scope, { id: "scope-past" })
    ] });
  }

  // src/access.tsx
  var DENY = { ask: "Deny", icon: "", q: "Deny this request? The agent gets no access.", keep: "Keep request", yes: "Yes, deny" };
  var DENY_MINE = { ask: "Deny for all", icon: "", q: "Deny it for everyone? Your approval is dropped and nobody can approve it any more.", keep: "Keep request", yes: "Yes, deny" };
  var STOP = { ask: "Stop access", icon: "revoke", q: "Stop this access now? The agent loses it at once.", keep: "Keep access", yes: "Yes, stop now" };
  function closeLabels(id) {
    const n2 = waitingOn(id), waiting = n2 === 1 ? "1 waiting request" : `${n2} waiting requests`;
    return {
      ask: "Close link",
      icon: "revoke",
      keep: "Keep link",
      q: n2 ? `Close this link? No agent can ask through it any more, and ${waiting} ${n2 === 1 ? "is" : "are"} refused.` : "Close this link? No agent can ask through it any more.",
      yes: n2 ? `Yes, close and refuse ${n2}` : "Yes, close link"
    };
  }
  var canShare = () => typeof navigator.share === "function" && window.matchMedia("(pointer: coarse)").matches;
  var Fact = ({ label, children }) => /* @__PURE__ */ a3("div", { class: "fact", children: [
    /* @__PURE__ */ a3("dt", { children: label }),
    /* @__PURE__ */ a3("dd", { children })
  ] });
  var Word = ({ children }) => /* @__PURE__ */ a3("span", { class: "word", children });
  var MoreBtn = ({ id, u: u3, isLink }) => /* @__PURE__ */ a3("div", { class: "tk-more", children: /* @__PURE__ */ a3(Btn, { class: "quiet more-btn", "aria-expanded": moreOpen(u3) ? "true" : "false", "aria-controls": moreOpen(u3) ? "m-" + id : void 0, onClick: () => toggleMore(id, isLink), "data-act": "more", "data-k": "more", children: [
    moreOpen(u3) ? "Hide details" : "All details",
    /* @__PURE__ */ a3(Icon, { name: "chev" })
  ] }) });
  var MoreBtnOnly = ({ id, u: u3 }) => /* @__PURE__ */ a3(Btn, { class: "quiet more-btn", "aria-expanded": moreOpen(u3) ? "true" : "false", "aria-controls": moreOpen(u3) ? "m-" + id : void 0, onClick: () => toggleMore(id, false), "data-act": "more", "data-k": "more", children: [
    moreOpen(u3) ? "Hide details" : "All details",
    /* @__PURE__ */ a3(Icon, { name: "chev" })
  ] });
  var Said = ({ u: u3 }) => /* @__PURE__ */ a3($, { children: u3.kept && /* @__PURE__ */ a3("p", { class: "said", role: "status", children: u3.kept }) });
  function Life({ r: r3, kind: kind2, sel }) {
    const step = (state, label, ...detail) => /* @__PURE__ */ a3("li", { class: "is-" + state, children: [
      /* @__PURE__ */ a3("span", { class: "life-k", children: label }),
      /* @__PURE__ */ a3("span", { children: detail })
    ] });
    const l3 = S2.links.find((x3) => x3.id === r3.link);
    const by = (p3) => p3 ? ["by ", /* @__PURE__ */ a3("b", { class: "word", children: who(clean(p3)) })] : "by a person";
    const got = r3.approvals, times = r3.approval_times, need = Math.max(r3.quorum || 1, got.length);
    const out = [
      step(
        "done",
        "Asked",
        clock(r3.created),
        day(r3.created),
        ", ",
        !l3 ? ["through a link ", /* @__PURE__ */ a3(Word, { children: String(r3.link || "").slice(0, 8) })] : isMe(l3.created_by) ? ["through your link, made ", /* @__PURE__ */ a3(Ago, { t: l3.created })] : ["through ", /* @__PURE__ */ a3("b", { children: `${clean(l3.created_by)}’s link` }), ", made ", /* @__PURE__ */ a3(Ago, { t: l3.created })]
      ),
      ...got.map((p3, i3) => step("done", `Approval ${i3 + 1} of ${need}`, /* @__PURE__ */ a3("b", { class: "word", children: who(clean(p3)) }), times[i3] ? [", ", clock(times[i3])] : null))
    ];
    if (r3.status === "pending") {
      for (let i3 = got.length; i3 < need; i3++) out.push(step(i3 === got.length ? "now" : "next", `Approval ${i3 + 1} of ${need}`, i3 === got.length && !r3.approved_by_me ? "waits for you" : "waits for another person"));
      out.push(step("next", "Then", `access for ${dur(sel || r3.ttl_seconds)}; the agent fetches it one time`));
      return /* @__PURE__ */ a3("ol", { class: "life", children: out });
    }
    if (r3.expires) {
      out.push(step("done", "Access", "created ", clock(r3.expires - spanOf(r3)), " for ", dur(spanOf(r3)), cutShort(r3) ? ` (approved: ${dur(r3.ttl_seconds)}; OpenBao allows no longer)` : ""));
      if (kind2 === "live") out.push(step(r3.delivered ? "done" : "now", "Agent", r3.delivered ? "has fetched its access" : "has not fetched its access yet"), step("now", "Ends", at2(r3.expires)));
      else out.push(step(r3.delivered ? "done" : "next", "Agent", r3.delivered ? "fetched its access" : "never fetched its access"));
    }
    if (kind2 === "past") {
      const when = r3.revoked_at ? [", ", at2(r3.revoked_at)] : "";
      out.push(r3.status === "denied" ? r3.denied_reason === "link_revoked" ? step("end", "Denied", "because its link was closed ", by(r3.denied_by), ". No access was given.") : step("end", "Denied", by(r3.denied_by), r3.denied_at ? [", ", at2(r3.denied_at)] : "", r3.denied_at ? ". No access was given." : ". No access was given. The time is not recorded.") : r3.status === "revoked" ? step("end", "Stopped", by(r3.revoked_by), when, r3.expires ? `, before its end (${at2(r3.expires)}).` : ".") : r3.status === "revoking" ? step("end", "Stopping", by(r3.revoked_by), when, ". The agent is already cut off. Cleanup continues.") : r3.expires ? step("end", "Expired", at2(r3.expires), ": it ran its full time.") : step("end", "Lapsed", at2(r3.created + 3600), ": nobody decided within 1 hour. No access was given."));
    }
    return /* @__PURE__ */ a3("ol", { class: "life", children: out });
  }
  function Details({ r: r3, u: u3, kind: kind2, sel }) {
    const l3 = S2.links.find((x3) => x3.id === r3.link);
    const hand = kind2 === "ask" && mineLink(l3) && !u3.busy ? handover() : "";
    return /* @__PURE__ */ a3("div", { class: "more", id: "m-" + r3.id, children: [
      /* @__PURE__ */ a3(Words, { say: [...reqSay(r3, kind2, kind2 === "ask" ? sel : 0), ...hand ? [hand] : []] }),
      /* @__PURE__ */ a3(Life, { r: r3, kind: kind2, sel }),
      /* @__PURE__ */ a3("dl", { class: "facts", children: [
        (String(r3.reason || "").length > 220 || kind2 === "live" || kind2 === "past") && /* @__PURE__ */ a3(Fact, { label: "Agent said", children: [
          /* @__PURE__ */ a3(Sr, { children: "(not checked by vibegrant) " }),
          /* @__PURE__ */ a3("span", { class: "says-full", children: clean(r3.reason) })
        ] }),
        /* @__PURE__ */ a3(Fact, { label: "Agent key", children: [
          /* @__PURE__ */ a3("span", { class: "mono", children: keyText(r3.key_fingerprint) }),
          /* @__PURE__ */ a3("span", { class: "sub", children: mineLink(l3) ? "The same agent shows the same key. Compare its start with what your agent printed." : `The same agent shows the same key. ${l3 ? clean(l3.created_by) : "The person who made the link"} can compare it with what their agent printed.` })
        ] }),
        r3.service_account && /* @__PURE__ */ a3(Fact, { label: "Runs as", children: [
          /* @__PURE__ */ a3(Word, { children: clean(r3.service_account) }),
          /* @__PURE__ */ a3("span", { class: "sub", children: "The Kubernetes service account made for this access." })
        ] }),
        l3 && /* @__PURE__ */ a3(Fact, { label: "Link", children: [
          "Made ",
          at2(l3.created),
          " by ",
          /* @__PURE__ */ a3("b", { class: "word", children: who(clean(l3.created_by)) }),
          ". Offers ",
          /* @__PURE__ */ a3(Word, { children: l3.entitlements.map(clean).join(", ") }),
          `. ${l3.used} of ${l3.max_requests} requests used. `,
          /* @__PURE__ */ a3("a", { class: "btn fact-go", href: "#l=" + l3.id, onClick: () => {
            try {
              history.replaceState(null, "", "#r=" + r3.id);
            } catch {
            }
          }, children: "Link page" })
        ] }),
        r3.status === "pending" && /* @__PURE__ */ a3(Fact, { label: "Decide by", children: [
          at2(r3.created + 3600),
          /* @__PURE__ */ a3("span", { class: "sub", children: "A request that nobody decides ends after 1 hour." })
        ] }),
        /* @__PURE__ */ a3(Fact, { label: "Request", children: /* @__PURE__ */ a3(Word, { children: r3.id }) })
      ] })
    ] });
  }
  function End({ r: r3, u: u3 }) {
    const { p: p3, when } = endOf(r3, at2), other = p3 ? isMe(p3) ? "you" : p3 : null;
    return /* @__PURE__ */ a3("div", { class: "tk-time end result", role: "status", tabIndex: -1, "data-k": "result", children: [
      /* @__PURE__ */ a3(EndWord, { s: pastKey(r3), word: pastWord(r3), age: freshAge(u3, r3.status) }),
      " ",
      (when || other) && /* @__PURE__ */ a3("p", { class: "end-by", "aria-hidden": "true", children: [
        other && /* @__PURE__ */ a3("span", { "data-x": "1", children: clean(other) }),
        " ",
        when && /* @__PURE__ */ a3("span", { "data-x": "1", children: when })
      ] }),
      /* @__PURE__ */ a3(Sr, { children: " " + endText(r3) })
    ] });
  }
  function RequestCard({ r: r3, kind: kind2, l: l3 }) {
    const id = r3.id, u3 = ui(id), sel = chosen(r3, u3), level = riskOf(r3.marks);
    const busy = u3.busy && u3.busy.what === "approve" ? u3.busy.phase : null;
    const canEdit = kind2 === "ask" && !busy && presets(r3.ttl_seconds).length > 1;
    let time, extra = null;
    if (kind2 === "ask") {
      const fig = [/* @__PURE__ */ a3(Ring, { frac: sel / r3.ttl_seconds }), /* @__PURE__ */ a3("span", { class: "time-fig", "data-x": "1", children: dur(sel) })];
      time = /* @__PURE__ */ a3("div", { class: "tk-time", children: [
        /* @__PURE__ */ a3("span", { class: "time-cap", "aria-hidden": "true", children: sel < r3.ttl_seconds ? ["Access for (asked: ", /* @__PURE__ */ a3("s", { class: "time-was", "data-x": "1", children: dur(r3.ttl_seconds) }), ")"] : "Access for" }),
        canEdit ? /* @__PURE__ */ a3(
          "button",
          {
            type: "button",
            class: "time-edit",
            id: "g-" + id,
            "aria-expanded": u3.edit ? "true" : "false",
            "aria-controls": u3.edit ? "p-" + id : void 0,
            "aria-disabled": u3.arm ? "true" : void 0,
            "aria-label": `For ${durWords(sel)}${sel < r3.ttl_seconds ? `, shorter than the ${durWords(r3.ttl_seconds)} asked` : ", as asked"}. Change the time`,
            onClick: () => {
              if (!u3.arm) toggleEdit(id);
            },
            "data-act": "edit",
            "data-k": "edit",
            children: [
              fig,
              /* @__PURE__ */ a3(Icon, { name: "chev" })
            ]
          }
        ) : /* @__PURE__ */ a3("span", { class: "time-line time-set", id: "g-" + id, children: [
          /* @__PURE__ */ a3(Sr, { children: "for " }),
          fig
        ] })
      ] });
      if (u3.edit && canEdit && !u3.arm) {
        extra = /* @__PURE__ */ a3("fieldset", { class: "presets", id: "p-" + id, children: [
          /* @__PURE__ */ a3("legend", { class: "vh", children: "Approve for how long?" }),
          /* @__PURE__ */ a3("div", { class: "segs", children: presets(r3.ttl_seconds).map((t3) => /* @__PURE__ */ a3("label", { class: "seg", children: [
            /* @__PURE__ */ a3("input", { type: "radio", name: "ttl-" + id, value: t3, checked: t3 === sel, "aria-label": durWords(t3) + (t3 === r3.ttl_seconds ? ", as asked" : ""), onChange: () => {
              u3.ttl = t3;
              emit();
            }, "data-k": "ttl-" + t3 }),
            /* @__PURE__ */ a3("span", { "data-x": "1", children: dur(t3) })
          ] }, t3)) })
        ] });
      }
    } else if (kind2 === "mine") {
      time = /* @__PURE__ */ a3("div", { class: "tk-time", children: [
        /* @__PURE__ */ a3("span", { class: "time-cap", children: "Access for" }),
        /* @__PURE__ */ a3("span", { class: "time-line", children: [
          /* @__PURE__ */ a3(Ring, {}),
          /* @__PURE__ */ a3("span", { class: "time-fig", "data-x": "1", children: dur(r3.ttl_seconds) })
        ] })
      ] });
    } else if (kind2 === "live") {
      const end = r3.expires;
      time = /* @__PURE__ */ a3("div", { class: "tk-time", children: [
        /* @__PURE__ */ a3("span", { class: "time-cap", children: "Time left" }),
        /* @__PURE__ */ a3("span", { class: "time-line", children: [
          /* @__PURE__ */ a3(Ring, { until: end, total: spanOf(r3) }),
          /* @__PURE__ */ a3(Left, { class: "time-fig", until: end })
        ] }),
        /* @__PURE__ */ a3("span", { class: "time-cap", children: [
          "ends ",
          /* @__PURE__ */ a3("span", { "data-x": "1", children: clock(end) }),
          askedMore(r3) > 0 && [" · asked ", /* @__PURE__ */ a3("s", { class: "time-was", "data-x": "1", children: dur(askedMore(r3)) })]
        ] })
      ] });
    } else time = /* @__PURE__ */ a3(End, { r: r3, u: u3 });
    const back = u3.result ? /* @__PURE__ */ a3(Btn, { class: kind2 === "past" ? "primary" : "", onClick: done, "data-act": "done", "data-k": "done", children: "Back to Home" }, "done") : null;
    const need = (r3.quorum || 1) - r3.approvals.length;
    const stopCloses = kind2 === "live" && !!l3 && mineLink(l3) && isOpen(linkVm(l3)) && !waitingOn(l3.id);
    const two = (what, labels) => ({
      q: /* @__PURE__ */ a3(ConfirmBox, { u: u3, what, labels, onKeep: () => keep(id, false), onYes: () => settle(id, what) }),
      btn: /* @__PURE__ */ a3(ArmBtn, { u: u3, what, labels, onArm: () => arm(id, false, what) })
    });
    let bar = null;
    if (kind2 === "ask") {
      const deny = two("deny", DENY);
      const starts = need > 1 ? `Starts after ${need - 1 === 1 ? "1 more approval" : `${need - 1} more approvals`}.` : r3.approvals.length ? "Starts at once: yours is the last approval." : "Starts at once.";
      bar = /* @__PURE__ */ a3($, { children: [
        deny.q,
        /* @__PURE__ */ a3("p", { class: "vh", id: "n-" + id, children: starts }),
        !u3.arm && !busy && (r3.quorum || 1) > 1 && /* @__PURE__ */ a3("p", { class: "bar-hint", children: /* @__PURE__ */ a3("span", { children: `approval ${r3.approvals.length + 1} of ${r3.quorum}${need > 1 ? ": no access yet" : ""}` }) }),
        /* @__PURE__ */ a3("div", { class: "tk-go", hidden: !!u3.arm, children: [
          busy ? /* @__PURE__ */ a3(Btn, { off: busy === "send" || busy === "cancelling", onClick: () => cancelApprove(id), "data-act": "cancel", "data-k": "arm", children: "Cancel" }, "arm") : deny.btn,
          /* @__PURE__ */ a3(Btn, { class: "primary approve", "aria-describedby": `t-r w-${id} g-${id} n-${id}`, busy: !!busy, off: !!busy || !!u3.arm, onClick: () => approve(id), "data-act": "approve", "data-k": "approve", "data-level": level, children: busy ? busy === "prepare" ? "Preparing" : busy === "passkey" ? "Waiting for your passkey" : busy === "cancelling" ? "Cancelling" : "Creating access" : [/* @__PURE__ */ a3(Icon, { name: "check" }), /* @__PURE__ */ a3("span", { children: [
            "Approve ",
            /* @__PURE__ */ a3("span", { class: "approve-for", "data-x": "1", children: dur(sel) })
          ] })] }, "approve")
        ] })
      ] });
    } else if (kind2 === "mine") {
      const deny = two("deny", DENY_MINE);
      bar = /* @__PURE__ */ a3($, { children: [
        deny.q,
        /* @__PURE__ */ a3("p", { class: "vh", role: "status", children: "You approved. No access yet." }),
        /* @__PURE__ */ a3("div", { class: "tk-go", hidden: !!u3.arm, children: [
          deny.btn,
          back
        ] })
      ] });
    } else if (kind2 === "live") {
      const also = l3 && mineLink(l3) && isOpen(linkVm(l3)) && !waitingOn(l3.id) ? l3.id : "";
      const labels = also ? { ...STOP, q: "Stop this access now? The agent loses it at once. Your link is closed too, so that the agent cannot ask again.", yes: "Yes, stop and close link" } : STOP;
      const stop = { q: /* @__PURE__ */ a3(ConfirmBox, { u: u3, what: "revoke", labels, onKeep: () => keep(id, false), onYes: () => settle(id, "revoke", also) }), btn: /* @__PURE__ */ a3(ArmBtn, { u: u3, what: "revoke", labels, onArm: () => arm(id, false, "revoke") }) };
      bar = /* @__PURE__ */ a3($, { children: [
        stop.q,
        /* @__PURE__ */ a3("div", { class: "tk-go", hidden: !!u3.arm, children: [
          stop.btn,
          back
        ] })
      ] });
    } else if (back) bar = back;
    else if (l3 && mineLink(l3)) bar = /* @__PURE__ */ a3("div", { class: "tk-go", children: /* @__PURE__ */ a3(Btn, { onClick: () => again2(l3.id), "data-act": "again", "data-k": "again", children: [
      /* @__PURE__ */ a3(Icon, { name: "link" }),
      "New link"
    ] }) });
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("div", { class: "tk-slim", "aria-hidden": "true", children: /* @__PURE__ */ a3("div", { "data-level": level, children: [
        /* @__PURE__ */ a3("b", { children: clean(r3.entitlement) }),
        (kind2 === "ask" || kind2 === "mine") && /* @__PURE__ */ a3("span", { class: "slim-t", children: dur(kind2 === "ask" ? sel : r3.ttl_seconds) }),
        kind2 === "live" && /* @__PURE__ */ a3("span", { class: "slim-t", children: [
          /* @__PURE__ */ a3(Left, { until: r3.expires }),
          " left"
        ] })
      ] }) }),
      /* @__PURE__ */ a3("div", { class: "tk-top", "data-level": level, children: [
        /* @__PURE__ */ a3("div", { class: "tk-head", children: [
          /* @__PURE__ */ a3("div", { class: "tk-id", children: [
            /* @__PURE__ */ a3("h2", { class: "tk-what" + nb(r3.entitlement), id: "t-r", "data-x": "1", children: clean(r3.entitlement) }),
            " ",
            r3.description ? /* @__PURE__ */ a3("p", { class: "tk-desc", id: "d-" + id, "data-x": "1", children: clean(r3.description) }) : /* @__PURE__ */ a3("p", { class: "tk-desc", id: "d-" + id, children: "Not in the catalogue any more" }),
            r3.permissions && /* @__PURE__ */ a3("p", { class: "tk-allows", "data-x": "1", children: clean(r3.permissions) }),
            (kind2 === "ask" || kind2 === "mine") && r3.key_fingerprint && /* @__PURE__ */ a3("p", { class: "tk-key", children: [
              "Agent key ",
              /* @__PURE__ */ a3("span", { class: "mono", "data-x": "1", children: keyShort(r3.key_fingerprint) }),
              /* @__PURE__ */ a3(Sr, { children: ". Your agent printed the same if this request is its own." })
            ] }),
            /* @__PURE__ */ a3("span", { class: "vh", id: "w-" + id, children: [
              whereText(r3),
              ". "
            ] })
          ] }),
          time
        ] }),
        extra,
        r3.marks && r3.marks.length > 0 && /* @__PURE__ */ a3("div", { class: "tk-risk", children: /* @__PURE__ */ a3(MarksBig, { marks: r3.marks, u: u3, onTip: (x3) => toggleTip(id, x3) }) })
      ] }),
      kind2 !== "past" && u3.result && /* @__PURE__ */ a3("div", { class: "result", role: "status", tabIndex: -1, "data-k": "result", children: [
        /* @__PURE__ */ a3(Stamp, { s: u3.result.kind, word: u3.result.word, age: ageOf(u3.result.at, 700), pending: !!u3.result.pending }),
        u3.result.text && /* @__PURE__ */ a3("p", { children: u3.result.text })
      ] }),
      /* @__PURE__ */ a3(DiagramEl, { m: reqDiagram(r3, kind2, false, kind2 === "ask" ? sel : 0) }),
      (kind2 === "ask" || kind2 === "mine") && /* @__PURE__ */ a3("div", { class: "bubble", children: [
        /* @__PURE__ */ a3(Sr, { children: "The agent says (not checked by vibegrant): " }),
        /* @__PURE__ */ a3("blockquote", { class: "is-clamped", "data-x": "1", children: clean(r3.reason) }),
        /* @__PURE__ */ a3("span", { class: "unsure", "aria-hidden": "true", children: "agent says · not checked" })
      ] }),
      kind2 !== "ask" && l3 && mineLink(l3) && isOpen(linkVm(l3)) && /* @__PURE__ */ a3("div", { class: "link-still", children: [
        /* @__PURE__ */ a3("span", { class: "link-still-t", children: [
          /* @__PURE__ */ a3(Icon, { name: "link" }),
          /* @__PURE__ */ a3("b", { children: "open" }),
          /* @__PURE__ */ a3(Asks, { l: linkVm(l3) }),
          /* @__PURE__ */ a3("span", { class: "row-unit", children: "until" }),
          /* @__PURE__ */ a3("b", { "data-x": "1", children: clock(l3.expires) })
        ] }),
        /* @__PURE__ */ a3("span", { class: "link-still-go", children: [
          /* @__PURE__ */ a3("a", { class: "btn", href: "#l=" + l3.id, "data-k": "link", "aria-label": "Open the page of the link", onClick: () => {
            try {
              history.replaceState(null, "", "#r=" + id);
            } catch {
            }
          }, children: "Link page" }),
          !stopCloses && /* @__PURE__ */ a3(Btn, { class: "danger", off: lui(l3.id).arm === "close", "aria-expanded": lui(l3.id).arm === "close" ? "true" : "false", busy: !!lui(l3.id).busy, onClick: () => arm(l3.id, true, "close"), "data-act": "close-here", "data-k": "close-here", children: [
            /* @__PURE__ */ a3(Icon, { name: "revoke" }),
            "Close link"
          ] })
        ] }),
        /* @__PURE__ */ a3(ConfirmBox, { u: lui(l3.id), what: "close", labels: closeLabels(l3.id), onKeep: () => keep(l3.id, true), onYes: () => closeLink(l3.id) })
      ] }),
      /* @__PURE__ */ a3("div", { class: "tk-more tk-more2", children: [
        /* @__PURE__ */ a3(MoreBtnOnly, { id, u: u3 }),
        /* @__PURE__ */ a3(Btn, { class: "quiet signs-btn", "aria-haspopup": "dialog", "aria-label": "What the signs mean", onClick: () => openLegend(false), "data-k": "signs", children: [
          /* @__PURE__ */ a3(Icon, { name: "eye" }),
          "Signs"
        ] })
      ] }),
      moreOpen(u3) && /* @__PURE__ */ a3(Details, { r: r3, u: u3, kind: kind2, sel }),
      kind2 === "ask" && S2.minting && /* @__PURE__ */ a3("p", { class: "fail-line", id: "m-" + id, role: "status", children: [
        /* @__PURE__ */ a3("strong", { children: [
          "Creating access last failed ",
          /* @__PURE__ */ a3(Ago, { t: S2.minting.last_failed || S2.minting.failing_since }),
          ". "
        ] }),
        "The cluster did not accept OpenBao's sign-in. Approving tries again: it works if your administrator has repaired that since, and fails again if not."
      ] }),
      /* @__PURE__ */ a3(FailLine, { note: u3.note }),
      kind2 === "ask" && u3.note && u3.note.where !== "minor" && /* @__PURE__ */ a3(NoteBox, { class: "note said", role: "alert", note: u3.note }),
      /* @__PURE__ */ a3(Said, { u: u3 }),
      bar && /* @__PURE__ */ a3(Bar, { children: bar })
    ] });
  }
  function Offers({ l: l3 }) {
    const kinds = l3.entitlements.slice().sort((a4, b) => kindRank(entOf(a4)) - kindRank(entOf(b)) || String(a4).localeCompare(String(b)));
    return /* @__PURE__ */ a3("div", { class: "offers", children: [
      /* @__PURE__ */ a3("p", { class: "asks-left", children: /* @__PURE__ */ a3(Asks, { l: l3 }) }),
      /* @__PURE__ */ a3("ul", { class: "offer-list", children: kinds.map((name) => {
        const e3 = entOf(name);
        return /* @__PURE__ */ a3("li", { class: "offer", children: e3 ? /* @__PURE__ */ a3(EntBlock, { e: e3 }) : /* @__PURE__ */ a3("span", { class: "ent-name", "data-x": "1", children: clean(name) }) });
      }) })
    ] });
  }
  function LinkCard({ a: a4 }) {
    const l3 = a4.l, id = l3.id, u3 = lui(id), own = mineLink(l3), open = isOpen(l3);
    const word = linkWord(l3), key = word === "Closed" ? "closed" : word === "Used up" ? "used" : "expired";
    const url = own && open ? S2.issued.get(id) : void 0;
    const share = canShare(), labels = closeLabels(id);
    const newLink = (cls, sign) => /* @__PURE__ */ a3(Btn, { class: cls, off: open && !!u3.arm, onClick: () => again2(id), "data-act": "again", "data-k": "again", children: [
      sign && /* @__PURE__ */ a3(Icon, { name: "link" }),
      "New link"
    ] }, "again");
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("div", { class: "tk-top", children: /* @__PURE__ */ a3("div", { class: "tk-head", children: [
        /* @__PURE__ */ a3("div", { class: "tk-id", children: /* @__PURE__ */ a3("h2", { class: "tk-what tk-link", id: "t-r", children: [
          /* @__PURE__ */ a3(Icon, { name: "link" }),
          own ? "Your link" : `${clean(l3.created_by)}’s link`,
          /* @__PURE__ */ a3(Sr, { children: ` for ${l3.entitlements.map(clean).join(", ")}` })
        ] }) }),
        open ? /* @__PURE__ */ a3("div", { class: "tk-time", children: [
          /* @__PURE__ */ a3("span", { class: "time-cap", children: "agents can ask until" }),
          /* @__PURE__ */ a3("span", { class: "time-line", children: /* @__PURE__ */ a3("span", { class: "time-fig time-fig-s", "data-x": "1", children: clock(l3.expires) }) })
        ] }) : /* @__PURE__ */ a3("div", { class: "tk-time end result", role: "status", tabIndex: -1, "data-k": "result", children: [
          /* @__PURE__ */ a3(EndWord, { s: key, word, age: freshAge(u3, "closed") }),
          " ",
          key === "expired" && /* @__PURE__ */ a3("p", { class: "end-by", "aria-hidden": "true", children: /* @__PURE__ */ a3("span", { "data-x": "1", children: at2(l3.expires) }) }),
          key === "closed" && (l3.revoked_by || l3.revoked_at) && /* @__PURE__ */ a3("p", { class: "end-by", children: [
            l3.revoked_by && /* @__PURE__ */ a3("span", { "data-x": "1", children: [
              "by ",
              who(clean(l3.revoked_by))
            ] }),
            " ",
            l3.revoked_at && /* @__PURE__ */ a3("span", { "data-x": "1", children: at2(l3.revoked_at) })
          ] })
        ] })
      ] }) }),
      !(open && url && l3.used === 0) && /* @__PURE__ */ a3(DiagramEl, { m: linkDiagram(l3, false) }),
      open && /* @__PURE__ */ a3("p", { class: "vh wait-line", role: "status", children: l3.used ? "Waiting for the next agent to use this link." : "Waiting for an agent to use this link." }),
      open && url && /* @__PURE__ */ a3("div", { class: "linkbox", children: [
        /* @__PURE__ */ a3("textarea", { id: "link-url", class: "mono link-url", readOnly: true, rows: 2, spellcheck: false, "aria-label": "The link. Shown only until you close or reload vibegrant: copy it and give it to your agent", value: url, "data-k": "url", "data-x": "1" }),
        /* @__PURE__ */ a3("p", { class: "once once-now", children: [
          /* @__PURE__ */ a3(Icon, { name: "eye-off" }),
          "shown only now"
        ] }),
        l3.used === 0 && /* @__PURE__ */ a3("ol", { class: "hand-steps", "aria-label": "What to do: copy the link, paste it to your agent, then decide here when the agent asks", children: [
          /* @__PURE__ */ a3("li", { class: u3.copied || lui(id).note?.where === "copy" ? "is-done" : void 0, children: [
            /* @__PURE__ */ a3("span", { children: /* @__PURE__ */ a3(Icon, { name: "copy" }) }),
            /* @__PURE__ */ a3("b", { children: "Copy" })
          ] }),
          /* @__PURE__ */ a3("li", { "aria-hidden": "true", class: "hand-arrow", children: /* @__PURE__ */ a3(Icon, { name: "arrow" }) }),
          /* @__PURE__ */ a3("li", { children: [
            /* @__PURE__ */ a3("span", { children: /* @__PURE__ */ a3(Icon, { name: "robot" }) }),
            /* @__PURE__ */ a3("b", { children: "Paste to agent" })
          ] }),
          /* @__PURE__ */ a3("li", { "aria-hidden": "true", class: "hand-arrow", children: /* @__PURE__ */ a3(Icon, { name: "arrow" }) }),
          /* @__PURE__ */ a3("li", { children: [
            /* @__PURE__ */ a3("span", { children: /* @__PURE__ */ a3(Icon, { name: "check" }) }),
            /* @__PURE__ */ a3("b", { children: "Decide here" })
          ] })
        ] })
      ] }),
      open && !url && own && /* @__PURE__ */ a3("p", { class: "once once-gone", children: [
        /* @__PURE__ */ a3(Icon, { name: "eye-off" }),
        "Link text not shown again"
      ] }),
      /* @__PURE__ */ a3(Offers, { l: l3 }),
      open && own && /* @__PURE__ */ a3(Notify, { link: true }),
      /* @__PURE__ */ a3(MoreBtn, { id, u: u3, isLink: true }),
      moreOpen(u3) && /* @__PURE__ */ a3("div", { class: "more", id: "m-" + id, children: /* @__PURE__ */ a3(Words, { say: linkSay(l3) }) }),
      a4.reqs.length > 0 && /* @__PURE__ */ a3("div", { class: "thru", children: [
        /* @__PURE__ */ a3("h3", { class: "sec-h", children: "Requests" }),
        /* @__PURE__ */ a3("div", { class: "stack stack-rows", children: a4.reqs.map((r3) => /* @__PURE__ */ a3("div", { class: "slip", "data-form": "row", children: /* @__PURE__ */ a3(ReqRow, { r: r3, plain: true }) }, r3.id)) })
      ] }),
      /* @__PURE__ */ a3(FailLine, { note: u3.note }),
      u3.note && u3.note.where === "copy" && /* @__PURE__ */ a3(NoteBox, { class: "note said", note: u3.note }),
      /* @__PURE__ */ a3(Said, { u: u3 }),
      open ? /* @__PURE__ */ a3(Bar, { children: [
        /* @__PURE__ */ a3(ConfirmBox, { u: u3, what: "close", labels, onKeep: () => keep(id, true), onYes: () => closeLink(id) }),
        /* @__PURE__ */ a3("div", { class: "tk-go", hidden: !!u3.arm, children: [
          /* @__PURE__ */ a3(ArmBtn, { u: u3, what: "close", labels, onArm: () => arm(id, true, "close") }),
          url && /* @__PURE__ */ a3(Btn, { class: (share ? "" : "primary") + (u3.copied ? " is-done" : ""), off: !!u3.arm, onClick: () => copyLink(id), "data-act": "copy", "data-k": "copy", children: [
            u3.copied ? /* @__PURE__ */ a3(FreshIcon, { name: "check", age: freshAge(u3, "copied") }) : /* @__PURE__ */ a3(Icon, { name: "copy" }),
            u3.copied ? "Copied" : share ? "Copy" : "Copy link"
          ] }, "copy"),
          url && share && /* @__PURE__ */ a3(Btn, { class: "primary", off: !!u3.arm, onClick: () => shareLink(id), "data-act": "share", "data-k": "share", children: "Share link" }, "share"),
          own && !url && newLink("", false)
        ] })
      ] }) : own && /* @__PURE__ */ a3(Bar, { children: /* @__PURE__ */ a3("div", { class: "tk-go", children: newLink("", true) }) })
    ] });
  }
  function useHeadOut(key) {
    const box = _2(null);
    const [out, setOut] = s2(false);
    y2(() => {
      setOut(false);
      const top = box.current?.querySelector(".tk-top");
      if (!top || !("IntersectionObserver" in window)) return;
      const watch = new IntersectionObserver(([e3]) => setOut(!!e3 && e3.intersectionRatio < 0.2), { rootMargin: "-48px 0px 0px 0px", threshold: [0, 0.2, 0.5] });
      watch.observe(top);
      return () => watch.disconnect();
    }, [key]);
    return [(n2) => {
      box.current = n2;
    }, out];
  }
  var KICK = { ask: "Decide", mine: "Waiting for others", live: "Live", past: "Ended", ready: "Link", ended: "Link, ended" };
  function AccessView({ x: x3 }) {
    const [box, headOut] = useHeadOut(x3 ? x3.key + x3.stage : null);
    useFocusKept("req", S2.moved ? "#h-request" : null);
    const back = homeOf(x3), others = S2.lists.need.filter((r3) => r3.id !== (x3 && x3.key)).length;
    const gone = !x3 && !S2.seeking && S2.loaded;
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("div", { class: "vhead", children: [
        /* @__PURE__ */ a3("a", { class: "back", id: "req-back", href: "#" + back, children: [
          /* @__PURE__ */ a3(Icon, { name: "back" }),
          /* @__PURE__ */ a3("span", { id: "req-back-t", children: titleOf(back) })
        ] }),
        /* @__PURE__ */ a3("a", { class: "asks", id: "req-asks", href: "#now", hidden: !others, children: others === 1 ? "1 request needs you" : `${others} requests need you` })
      ] }),
      /* @__PURE__ */ a3("h1", { class: "vtitle vkick", id: "h-request", tabIndex: -1, children: x3 ? [KICK[x3.stage], /* @__PURE__ */ a3(Sr, { children: ": " + stageTitle(x3) })] : "Access" }),
      /* @__PURE__ */ a3("article", { id: "req", class: "ticket", ref: box, hidden: gone, "data-id": x3 ? x3.r ? x3.r.id : x3.l.id : void 0, "aria-labelledby": x3 ? "t-r" : void 0, "data-headout": headOut ? "true" : void 0, children: x3 && (x3.r ? /* @__PURE__ */ a3(RequestCard, { r: x3.r, kind: x3.stage, l: x3.l }, x3.r.id) : /* @__PURE__ */ a3(LinkCard, { a: x3.a }, x3.l.id)) }),
      /* @__PURE__ */ a3("div", { id: "req-none", class: "empty", hidden: !gone, children: [
        /* @__PURE__ */ a3("p", { class: "empty-line", id: "req-none-line", children: S2.access ? "This link is not in your list. Links are removed 7 days after they end." : "This request is not in your list. It was removed after 7 days, or it is for a kind of access that you cannot approve." }),
        /* @__PURE__ */ a3("a", { class: "btn", href: "#now", children: "Go to Home" })
      ] })
    ] });
  }

  // src/chooser.tsx
  var RANGE = "From 1 to 20 times.";
  var VALID = [["15m", "15 min"], ["1h", "1 h"], ["8h", "8 h"]];
  var RANK = { none: 0, raised: 1, high: 2 };
  var clamp = (text) => {
    const n2 = Math.round(Number(text));
    return Number.isFinite(n2) ? Math.min(20, Math.max(1, n2)) : 1;
  };
  function Chooser() {
    const list = me().entitlements.slice().sort((a4, b) => RANK[riskOf(a4.marks)] - RANK[riskOf(b.marks)] || a4.marks.length - b.marks.length || String(a4.name).localeCompare(String(b.name)));
    const [form, setForm] = s2(() => {
      const again3 = S2.prefill;
      S2.prefill = null;
      return { ...again3 || defaultSetup(), count: String((again3 || defaultSetup()).max_requests), again: !!again3, open: false, err: "", range: RANGE };
    });
    const set = (patch) => setForm((f4) => ({ ...f4, err: "", again: false, ...patch }));
    const n2 = clamp(form.count), making = useMaking("give"), asks = S2.lists.need.length;
    const stepTo = (to, edge) => set({ count: String(to), range: edge ? `${edge} ${RANGE}` : RANGE });
    function submit(ev) {
      ev.preventDefault();
      if (making.busy) return;
      const entitlements = list.map((e3) => e3.name).filter((name) => form.entitlements.includes(name));
      if (!entitlements.length) {
        setForm((f4) => ({ ...f4, err: "Choose at least one." }));
        document.querySelector('#ents input[name="ent"]')?.focus();
        return;
      }
      set({ count: String(n2) });
      makeLink({ entitlements, max_requests: n2, valid: form.valid }, "give");
    }
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("div", { class: "vhead", children: [
        /* @__PURE__ */ a3("a", { class: "back", id: "give-back", href: "#now", children: [
          /* @__PURE__ */ a3(Icon, { name: "back" }),
          /* @__PURE__ */ a3("span", { children: "Home" })
        ] }),
        /* @__PURE__ */ a3("a", { class: "askn", id: "give-asks", href: "#now", hidden: !asks, children: asks === 1 ? "1 request needs you" : `${asks} requests need you` })
      ] }),
      /* @__PURE__ */ a3("h1", { class: "vtitle", id: "h-give", tabIndex: -1, children: "New link" }),
      /* @__PURE__ */ a3("form", { id: "form-give", class: "flow", noValidate: true, onSubmit: submit, children: [
        /* @__PURE__ */ a3(
          Btn,
          {
            id: "limits-open",
            class: "quiet limits-open",
            "aria-expanded": form.open ? "true" : "false",
            "aria-controls": "limits",
            onClick: () => {
              setForm((f4) => ({ ...f4, open: !f4.open }));
              if (!form.open) setTimeout(() => document.getElementById("limits")?.scrollIntoView({ block: "nearest" }), 0);
            },
            children: [
              /* @__PURE__ */ a3(Icon, { name: "link" }),
              /* @__PURE__ */ a3("span", { id: "limits-sum", "aria-label": `Limits of the link: ${n2 === 1 ? "an agent can ask 1 time" : `agents can ask ${n2} times`}, within ${dur(parseDur(form.valid))}`, children: [
                /* @__PURE__ */ a3("span", { class: "askn", children: [
                  /* @__PURE__ */ a3("span", { class: "asks-signs", "aria-hidden": "true", children: n2 <= 6 ? Array.from({ length: n2 }, () => /* @__PURE__ */ a3("span", { children: /* @__PURE__ */ a3(Icon, { name: "agent" }) })) : /* @__PURE__ */ a3("span", { children: /* @__PURE__ */ a3(Icon, { name: "agent" }) }) }),
                  /* @__PURE__ */ a3("span", { class: "asks-n", children: n2 === 1 ? "1 request" : `${n2} requests` })
                ] }),
                /* @__PURE__ */ a3("span", { class: "give-t", children: [
                  /* @__PURE__ */ a3(Icon, { name: "clock" }),
                  "open ",
                  dur(parseDur(form.valid))
                ] })
              ] }),
              /* @__PURE__ */ a3(Icon, { name: "chev" })
            ]
          }
        ),
        /* @__PURE__ */ a3("div", { id: "limits", class: "limits", hidden: !form.open, children: [
          /* @__PURE__ */ a3("div", { class: "field", children: [
            /* @__PURE__ */ a3("label", { for: "nreq", id: "nreq-label", children: "Requests" }),
            /* @__PURE__ */ a3("div", { class: "stepper", children: [
              /* @__PURE__ */ a3("button", { type: "button", class: "btn step", id: "nreq-less", "aria-label": "One time fewer", "aria-disabled": n2 <= 1 ? "true" : void 0, onClick: () => stepTo(Math.max(1, n2 - 1), n2 - 1 <= 1 ? "1 is the least." : ""), children: /* @__PURE__ */ a3(Icon, { name: "minus" }) }),
              /* @__PURE__ */ a3(
                "input",
                {
                  id: "nreq",
                  type: "number",
                  inputMode: "numeric",
                  min: "1",
                  max: "20",
                  step: "1",
                  value: form.count,
                  onInput: (ev) => set({ count: ev.currentTarget.value }),
                  onBlur: () => set({ count: String(n2), range: form.count.trim() !== String(n2) ? `Changed to ${n2}. ${RANGE}` : RANGE })
                }
              ),
              /* @__PURE__ */ a3("button", { type: "button", class: "btn step", id: "nreq-more", "aria-label": "One time more", "aria-disabled": n2 >= 20 ? "true" : void 0, onClick: () => stepTo(Math.min(20, n2 + 1), n2 + 1 >= 20 ? "20 is the most." : ""), children: /* @__PURE__ */ a3(Icon, { name: "plus" }) })
            ] }),
            /* @__PURE__ */ a3("p", { class: "note", id: "nreq-note", role: "status", children: form.range })
          ] }),
          /* @__PURE__ */ a3("fieldset", { class: "field", children: [
            /* @__PURE__ */ a3("legend", { children: "Link open for" }),
            /* @__PURE__ */ a3("div", { class: "segs", id: "valid", children: VALID.map(([value, words]) => /* @__PURE__ */ a3("label", { class: "seg", children: [
              /* @__PURE__ */ a3("input", { type: "radio", name: "valid", value, checked: form.valid === value, onChange: () => set({ valid: value }) }),
              /* @__PURE__ */ a3("span", { children: words })
            ] }, value)) })
          ] })
        ] }),
        /* @__PURE__ */ a3("fieldset", { id: "fs-ents", "aria-labelledby": "h-give", children: [
          /* @__PURE__ */ a3("div", { id: "ents", class: "opts", children: [
            list.map((e3) => /* @__PURE__ */ a3("label", { class: "opt", children: [
              /* @__PURE__ */ a3(
                "input",
                {
                  type: "checkbox",
                  name: "ent",
                  value: e3.name,
                  checked: form.entitlements.includes(e3.name),
                  onChange: (ev) => set({ entitlements: ev.currentTarget.checked ? [...form.entitlements, e3.name] : form.entitlements.filter((x3) => x3 !== e3.name) })
                }
              ),
              /* @__PURE__ */ a3("span", { class: "opt-box", children: /* @__PURE__ */ a3(EntBlock, { e: e3 }) })
            ] }, e3.name)),
            !list.length && /* @__PURE__ */ a3("p", { class: "empty-line", children: "Your administrator has not let you approve anything, so you cannot give access." })
          ] }),
          /* @__PURE__ */ a3("p", { class: "field-err", id: "ents-err", role: "alert", hidden: !form.err, children: form.err }),
          /* @__PURE__ */ a3("p", { class: "flow-what", id: "give-last", hidden: !form.again, children: "The same as that access. Change it if you need." })
        ] }),
        /* @__PURE__ */ a3(Bar, { children: [
          making.note("mklink-note"),
          !form.entitlements.length && /* @__PURE__ */ a3("p", { class: "bar-hint", id: "mklink-hint", children: "Choose at least one kind of access above." }),
          /* @__PURE__ */ a3("button", { type: "submit", class: "btn primary", id: "mklink", "aria-busy": making.busy ? "true" : void 0, "aria-disabled": making.busy || !form.entitlements.length ? "true" : void 0, children: making.label || "Create link" })
        ] })
      ] })
    ] });
  }

  // src/settings.tsx
  function serviceName(host) {
    const h3 = String(host || "");
    const known = /(^|\.)googleapis\.com$|(^|\.)google\.com$/.test(h3) ? "Google (Chrome or Android)" : /(^|\.)push\.apple\.com$/.test(h3) ? "Apple (iPhone, iPad or Mac)" : /(^|\.)mozilla\.com$/.test(h3) ? "Mozilla (Firefox)" : /(^|\.)windows\.com$/.test(h3) ? "Microsoft (Windows or Edge)" : "";
    return known || clean(h3 || "an unknown service");
  }
  function Notifications() {
    const p3 = S2.push, on2 = p3.state === "on", list = p3.devices || [];
    const [asking, setAsking] = s2("");
    return /* @__PURE__ */ a3("div", { class: "setting", children: [
      /* @__PURE__ */ a3(Icon, { name: "bell" }),
      /* @__PURE__ */ a3("div", { class: "setting-text", children: [
        /* @__PURE__ */ a3("h2", { id: "push-label", children: "Notifications" }),
        /* @__PURE__ */ a3("p", { id: "push-state", class: "setting-state", children: PUSH_TEXT[p3.state] })
      ] }),
      /* @__PURE__ */ a3(
        "button",
        {
          type: "button",
          class: "switch",
          id: "push-switch",
          role: "switch",
          "aria-checked": on2 ? "true" : "false",
          "aria-labelledby": "push-label",
          "aria-describedby": "push-state",
          "aria-disabled": p3.state === "unsupported" || p3.state === "checking" ? "true" : void 0,
          "aria-busy": p3.busy ? "true" : void 0,
          onClick: togglePush,
          children: [
            /* @__PURE__ */ a3("span", { class: "switch-track", "aria-hidden": "true", children: /* @__PURE__ */ a3("span", { class: "switch-thumb" }) }),
            /* @__PURE__ */ a3("span", { class: "switch-word", id: "push-word", children: on2 ? "On" : "Off" })
          ]
        }
      ),
      /* @__PURE__ */ a3(NoteBox, { id: "push-note", class: "note setting-note", note: p3.note }),
      /* @__PURE__ */ a3("div", { class: "setting-note devices", id: "push-devices", children: [
        list.length > 0 && /* @__PURE__ */ a3("h3", { children: list.length === 1 ? "1 device gets your notifications" : `${list.length} devices get your notifications` }),
        list.length > 0 && /* @__PURE__ */ a3("ul", { children: list.map((d3) => /* @__PURE__ */ a3("li", { class: "device", children: [
          /* @__PURE__ */ a3("span", { class: "device-t", children: [
            /* @__PURE__ */ a3("b", { children: d3.id === p3.here ? "This device" : "Another device" }),
            /* @__PURE__ */ a3("span", { class: "sub pair", children: [
              /* @__PURE__ */ a3("span", { children: [
                "notifications come through ",
                serviceName(d3.service)
              ] }),
              d3.added ? /* @__PURE__ */ a3("span", { children: [
                "added ",
                /* @__PURE__ */ a3(Ago, { t: d3.added })
              ] }) : null
            ] })
          ] }),
          d3.id === p3.here ? null : /* @__PURE__ */ a3(Btn, { class: "danger", off: asking === d3.id, "aria-expanded": asking === d3.id ? "true" : "false", onClick: () => setAsking(d3.id), "aria-label": `Remove the other device (${clean(d3.service || "")})`, busy: p3.removing === d3.id, "data-k": "rm-" + d3.id, children: p3.removing === d3.id ? "Removing…" : "Remove" }),
          asking === d3.id && /* @__PURE__ */ a3("div", { class: "confirm-box device-q", role: "group", "aria-label": "Remove this device?", children: [
            /* @__PURE__ */ a3("p", { class: "confirm-q", children: "Remove this device? It gets no more notifications for you." }),
            /* @__PURE__ */ a3("div", { class: "confirm-go confirm-stack", children: [
              /* @__PURE__ */ a3(Btn, { class: "confirm", onClick: () => {
                setAsking("");
                removeDevice(d3.id);
              }, "data-k": "yes", children: "Yes, remove" }),
              /* @__PURE__ */ a3(Btn, { onClick: () => setAsking(""), "data-k": "keep", children: "Keep device" })
            ] })
          ] })
        ] }, d3.id)) })
      ] })
    ] });
  }
  function Session() {
    const [state, setState] = s2("");
    const [note, setNote] = s2(null);
    const button = _2(null), stay = _2(null);
    y2(() => {
      if (state === "ask") {
        stay.current?.focus();
        stay.current?.closest(".setting")?.scrollIntoView({ block: "nearest" });
      }
    }, [state]);
    const end = sessionEnd();
    async function yes() {
      setState("busy");
      try {
        await signOut();
      } catch (e3) {
        setState("");
        setNote(errNote("Not signed out.", e3, "You are still signed in."));
      }
    }
    return /* @__PURE__ */ a3("div", { class: "setting", children: [
      /* @__PURE__ */ a3(Icon, { name: "person" }),
      /* @__PURE__ */ a3("div", { class: "setting-text", children: [
        /* @__PURE__ */ a3("h2", { children: [
          /* @__PURE__ */ a3(Sr, { children: "Signed in as " }),
          /* @__PURE__ */ a3("span", { id: "me-name", children: me().person })
        ] }),
        /* @__PURE__ */ a3("p", { class: "setting-state", id: "session-state", children: (end ? `Signed in until ${at2(end)}. ` : "A sign-in lasts 12 hours. ") + "Sign out ends it on all your devices." })
      ] }),
      /* @__PURE__ */ a3(
        "button",
        {
          type: "button",
          class: "btn danger",
          id: "logout",
          ref: button,
          "aria-busy": state === "busy" ? "true" : void 0,
          "aria-disabled": state ? "true" : void 0,
          onClick: () => {
            if (!state) {
              setNote(null);
              setState("ask");
            }
          },
          children: state === "busy" ? "Signing out" : "Sign out"
        }
      ),
      /* @__PURE__ */ a3(NoteBox, { id: "logout-note", class: "note setting-note", note, children: state === "ask" && [
        /* @__PURE__ */ a3("p", { class: "confirm-q", children: "Sign out? This ends your sign-in on all your devices." }),
        /* @__PURE__ */ a3("div", { class: "confirm-go confirm-stack", children: [
          /* @__PURE__ */ a3("button", { type: "button", class: "btn confirm", "data-out": "yes", onClick: yes, children: "Yes, sign out" }),
          /* @__PURE__ */ a3("button", { type: "button", class: "btn", "data-out": "stay", ref: stay, onClick: () => {
            setState("");
            button.current?.focus();
          }, children: "Stay signed in" })
        ] })
      ] })
    ] });
  }
  function Catalogue() {
    const [open, setOpen] = s2(false);
    const list = me().entitlements;
    return /* @__PURE__ */ a3("div", { class: "setting", children: [
      /* @__PURE__ */ a3(Icon, { name: "check" }),
      /* @__PURE__ */ a3("div", { class: "setting-text", children: [
        /* @__PURE__ */ a3("h2", { children: "You can approve" }),
        /* @__PURE__ */ a3("p", { class: "setting-state", id: "cat-state", children: list.length ? `${list.length === 1 ? "1 kind" : `${list.length} kinds`} of access: ${list.map((e3) => e3.name).join(", ")}.` : "Nothing. Ask your administrator to add you as an approver." })
      ] }),
      /* @__PURE__ */ a3(Btn, { id: "cat-open", "aria-expanded": open ? "true" : "false", "aria-controls": "catalogue", hidden: !list.length, onClick: () => setOpen(!open), children: open ? "Hide" : list.length === 1 ? "Show it" : `Show all ${list.length}` }),
      /* @__PURE__ */ a3("div", { id: "catalogue", class: "setting-note stack stack-rows", hidden: !open, children: list.map((e3) => /* @__PURE__ */ a3("article", { class: "slip", "aria-label": e3.name, "data-form": "row", children: /* @__PURE__ */ a3("div", { class: "cat", children: /* @__PURE__ */ a3(EntBlock, { e: e3 }) }) }, e3.name)) })
    ] });
  }
  function Settings() {
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("h1", { class: "vtitle", id: "h-settings", tabIndex: -1, children: "Settings" }),
      /* @__PURE__ */ a3("div", { class: "ticket", children: [
        /* @__PURE__ */ a3(Notifications, {}),
        /* @__PURE__ */ a3(Session, {}),
        /* @__PURE__ */ a3(Catalogue, {}),
        /* @__PURE__ */ a3("div", { class: "setting", children: [
          /* @__PURE__ */ a3(Icon, { name: "eye" }),
          /* @__PURE__ */ a3("div", { class: "setting-text", children: [
            /* @__PURE__ */ a3("h2", { children: "What the signs mean" }),
            /* @__PURE__ */ a3("p", { class: "setting-state", children: "The pictures of an access, each part with its name." })
          ] }),
          /* @__PURE__ */ a3(Btn, { id: "help-open", "aria-haspopup": "dialog", onClick: () => openLegend(false), children: "Show the signs" })
        ] })
      ] })
    ] });
  }
  function Legend() {
    const dialog = _2(null);
    const open = S2.legend;
    const show = (d3) => {
      dialog.current = d3;
      if (d3 && open && !d3.open) d3.showModal();
      if (d3 && !open && d3.open) d3.close();
    };
    function closed() {
      const first = S2.legend?.first;
      S2.legend = null;
      legendClosed();
      emit();
      if (!first) (document.getElementById("help-open") || document.querySelector('#req [data-k="signs"]'))?.focus();
    }
    const who2 = S2.me ? S2.me.person : "you";
    const base = { plain: true, by: who2, used: true, access: "gate", slots: [], target: { wide: false, names: [], idle: true } };
    const part = (pic, word) => /* @__PURE__ */ a3("li", { children: [
      /* @__PURE__ */ a3("span", { class: "lg-pic", "aria-hidden": "true", children: pic }),
      /* @__PURE__ */ a3("span", { class: "lg-w", children: word })
    ] });
    const line = (m3) => /* @__PURE__ */ a3(AccWire, { m: { ...base, ...m3 }, labels: false });
    return /* @__PURE__ */ a3("dialog", { id: "help", class: "help", "aria-labelledby": "help-title", ref: show, onClose: closed, children: [
      /* @__PURE__ */ a3("div", { class: "help-head", children: [
        /* @__PURE__ */ a3("h2", { id: "help-title", children: "What the signs mean" }),
        /* @__PURE__ */ a3(Btn, { class: "quiet", "aria-label": "Close", onClick: () => dialog.current?.close(), "data-k": "x", children: /* @__PURE__ */ a3(Icon, { name: "x" }) })
      ] }),
      /* @__PURE__ */ a3("div", { id: "legend", class: "lg", children: open && /* @__PURE__ */ a3($, { children: [
        /* @__PURE__ */ a3(Sr, { children: "A picture shows every access, read from left to right: the person whose link it is, the link, the agent, the approvals, and the target that the access reaches." }),
        /* @__PURE__ */ a3(DiagramEl, { m: { ...base, slots: [{ open: true, mine: true }], target: { wide: false, names: [] }, names: { person: "person", link: "link", acc: "approval", target: "target" } } }),
        /* @__PURE__ */ a3("h3", { children: "Target" }),
        /* @__PURE__ */ a3("ul", { class: "lg-row", children: [
          part(/* @__PURE__ */ a3(Grid, { wide: true, form: "bare" }), "whole cluster"),
          part(/* @__PURE__ */ a3(Grid, { wide: false, form: "bare" }), "one namespace")
        ] }),
        /* @__PURE__ */ a3("h3", { children: "Link" }),
        /* @__PURE__ */ a3("ul", { class: "lg-row", children: [
          part(/* @__PURE__ */ a3(LinkWire, { used: false, name: "" }), "not used"),
          part(/* @__PURE__ */ a3(LinkWire, { used: true, name: "" }), "used")
        ] }),
        /* @__PURE__ */ a3("h3", { children: "Approval" }),
        /* @__PURE__ */ a3("ul", { class: "lg-row", children: [
          part(/* @__PURE__ */ a3("span", { class: "gate", children: /* @__PURE__ */ a3(OpenSlot, { mine: true, bare: true, text: initialOf(who2) }) }), "yours, open"),
          part(/* @__PURE__ */ a3("span", { class: "gate", children: /* @__PURE__ */ a3("span", { class: "av is-open", children: /* @__PURE__ */ a3(Icon, { name: "person" }) }) }), "another, open"),
          part(/* @__PURE__ */ a3("span", { class: "gate", children: /* @__PURE__ */ a3(Avatar, { p: who2, state: "done" }) }), "given")
        ] }),
        /* @__PURE__ */ a3("h3", { children: "Access" }),
        /* @__PURE__ */ a3("ul", { class: "lg-row", children: [
          part(line({ slots: [{ open: true, mine: true }] }), "waiting"),
          part(line({ access: "live", slots: [{ p: who2 }] }), "live"),
          part(line({ access: "cut", cut: "revoked", slots: [{ p: who2 }] }), "ended")
        ] }),
        /* @__PURE__ */ a3("h3", { children: "Agent" }),
        /* @__PURE__ */ a3("ul", { class: "lg-row", children: [
          part(/* @__PURE__ */ a3(Bot, {}), "asked"),
          part(/* @__PURE__ */ a3(Bot, { fetched: true }), "has access")
        ] }),
        /* @__PURE__ */ a3("h3", { children: "Can do" }),
        /* @__PURE__ */ a3("ul", { class: "lg-marks", children: MARK_WORDS.map(([x3, means, sign]) => /* @__PURE__ */ a3("li", { children: [
          /* @__PURE__ */ a3("span", { class: "lg-mark", "aria-hidden": "true", children: [
            /* @__PURE__ */ a3(Icon, { name: sign }),
            /* @__PURE__ */ a3("b", { children: x3 })
          ] }),
          /* @__PURE__ */ a3(Sr, { children: x3 + ": " }),
          /* @__PURE__ */ a3("span", { class: "lg-w", children: means })
        ] })) })
      ] }) }),
      /* @__PURE__ */ a3("div", { class: "help-foot", children: /* @__PURE__ */ a3(Btn, { id: "help-close", class: "primary", onClick: () => dialog.current?.close(), children: "Close" }) })
    ] });
  }

  // src/signin.tsx
  var REST = { busy: "", waits: "", note: null, bad: [] };
  var FIELD = { autocapitalize: "none", autocorrect: false, spellcheck: false, required: true };
  function SignIn() {
    const [enrol, setEnrol] = s2(false);
    const [name, setName] = s2(storedName);
    const [code, setCode] = s2("");
    const [p3, setP] = s2(REST);
    const fields = { name: _2(null), ename: _2(null), code: _2(null), login: _2(null) };
    const at3 = (field) => {
      setTimeout(() => fields[field].current?.focus(), 0);
    };
    const fail = (note2, bad = []) => setP({ ...REST, note: note2, bad });
    y2(() => {
      if (S2.flash) at3(name ? "login" : "name");
    }, [S2.flash]);
    async function signIn(ev) {
      ev.preventDefault();
      if (p3.busy) return;
      const who2 = name.trim();
      if (!who2) {
        fail({ kind: "err", lead: "Your name is missing.", text: "Type the name your administrator gave you." }, ["name"]);
        at3("name");
        return;
      }
      setP({ ...REST, busy: "Preparing" });
      try {
        const s3 = await server.loginStart(who2);
        setP({ ...REST, busy: "Waiting for your passkey", waits: "Your device asks for your fingerprint, face or PIN." });
        const credential = await assertPasskey(s3);
        setP({ ...REST, busy: "Signing in" });
        await server.loginFinish(s3.ceremony, credential);
        rememberName(who2);
        await enter();
      } catch (e3) {
        const c3 = codeOf(e3);
        if (c3 === "passkey_not_done" || c3 === "passkey_failed" || c3 === "forbidden") fail({ kind: "err", lead: "Not signed in.", code: c3, raw: e3.message, text: `The passkey check for “${who2}” did not finish, or this device has no passkey for that name. Check the name (capital letters count) and try again. New on this device? Use “Set up with a code”.` });
        else fail(errNote("Not signed in.", e3, ""));
      }
    }
    async function setUp(ev) {
      ev.preventDefault();
      if (p3.busy) return;
      const who2 = name.trim(), c3 = code.trim();
      if (!who2 || !c3) {
        fail({ kind: "err", lead: !who2 ? "Your name is missing." : "The code is missing.", text: "Type your name and the one-time code from your administrator." }, [...who2 ? [] : ["ename"], ...c3 ? [] : ["code"]]);
        at3(!who2 ? "ename" : "code");
        return;
      }
      setP({ ...REST, busy: "Checking the code" });
      let started = false;
      try {
        const s3 = await server.enrolStart(who2, c3);
        started = true;
        setP({ ...REST, busy: "Waiting for your device", waits: "Your device asks you to create a passkey for vibegrant." });
        const credential = await createPasskey(s3);
        setP({ ...REST, busy: "Saving the passkey" });
        await server.enrolFinish(s3.ceremony, credential);
        rememberName(who2);
        saveSteps({ fresh: true }, who2);
        await enter("Your passkey is created. You are signed in.");
      } catch (e3) {
        if (codeOf(e3) === "forbidden" && !started) {
          const cap = /[A-Z]/.test(who2);
          fail({ kind: "err", lead: "Not set up.", raw: e3.message, text: cap ? `Names are matched exactly. Try “${who2.toLowerCase()}” with small letters. Your code is still valid.` : "The name or the code is not right. Type both exactly as your administrator gave them. Your code is still valid." }, cap ? ["ename"] : []);
          setTimeout(() => {
            const f4 = cap ? fields.ename.current : fields.code.current;
            f4?.focus();
            f4?.select();
          }, 0);
        } else if (started) {
          const x3 = explain(e3, "");
          fail({ kind: "err", lead: "No passkey was created.", raw: x3.raw, text: `${x3.text} The code is used up now: ask your administrator for a new one.`.trim() });
        } else fail(errNote("Not set up.", e3, "Your code is still good."));
      }
    }
    const input = (id, value, set, autocomplete) => /* @__PURE__ */ a3(
      "input",
      {
        id,
        ref: fields[id],
        name: id === "code" ? "code" : "username",
        type: "text",
        autocomplete,
        ...FIELD,
        class: p3.bad.includes(id) ? "is-bad" : void 0,
        value,
        onInput: (ev) => {
          set(ev.currentTarget.value);
          if (p3.note && !p3.busy) setP(REST);
        }
      }
    );
    const button = (id, label2) => /* @__PURE__ */ a3("button", { type: "submit", class: "btn primary", id, ref: id === "login" ? fields.login : void 0, "aria-busy": p3.busy ? "true" : void 0, "aria-disabled": p3.busy ? "true" : void 0, children: p3.busy || label2 });
    const note = (id) => /* @__PURE__ */ a3(NoteBox, { id, note: p3.note, children: p3.waits && [/* @__PURE__ */ a3("p", { children: p3.waits }), /* @__PURE__ */ a3(Btn, { onClick: cancelCeremony, children: "Cancel" })] });
    const label = "Your name, exactly as your administrator wrote it";
    const errAbove = !!p3.note && p3.note.kind === "err" && !p3.waits && p3.bad.length > 0;
    return /* @__PURE__ */ a3("section", { id: "signin", class: "door", children: [
      /* @__PURE__ */ a3("h1", { id: "door-title", children: enrol ? "Set up this device" : "Sign in" }),
      /* @__PURE__ */ a3("p", { class: "lede", id: "door-lede", hidden: enrol, children: "Approve short-lived cluster access for your AI agents." }),
      /* @__PURE__ */ a3("p", { id: "signin-flash", class: "flash", role: "status", hidden: !S2.flash, children: S2.flash }),
      !enrol && !storedName() && /* @__PURE__ */ a3("p", { class: "first-time", id: "first-time", children: [
        /* @__PURE__ */ a3("span", { children: "First time on this device?" }),
        /* @__PURE__ */ a3(Btn, { id: "to-enrol-top", onClick: () => {
          setEnrol(true);
          setP(REST);
          at3(name ? "code" : "ename");
        }, children: "Set up with a code" })
      ] }),
      /* @__PURE__ */ a3("form", { id: "form-login", noValidate: true, hidden: enrol, onSubmit: signIn, children: [
        /* @__PURE__ */ a3("label", { for: "name", children: label }),
        input("name", name, setName, "username webauthn"),
        errAbove && note("login-note"),
        button("login", "Sign in with passkey"),
        !errAbove && note("login-note"),
        /* @__PURE__ */ a3("div", { class: "alt", hidden: !storedName(), children: [
          /* @__PURE__ */ a3("p", { children: "No passkey on this device?" }),
          /* @__PURE__ */ a3(Btn, { id: "to-enrol", onClick: () => {
            setEnrol(true);
            setP(REST);
            at3(name ? "code" : "ename");
          }, children: "Set up with a code" })
        ] })
      ] }),
      /* @__PURE__ */ a3("form", { id: "form-enrol", noValidate: true, hidden: !enrol, onSubmit: setUp, children: [
        /* @__PURE__ */ a3("p", { class: "lede", children: "Your administrator gave you a one-time code. With it you create a passkey: your fingerprint, face or screen lock." }),
        /* @__PURE__ */ a3("label", { for: "ename", children: label }),
        input("ename", name, setName, "username"),
        /* @__PURE__ */ a3("label", { for: "code", children: "One-time code" }),
        input("code", code, setCode, "one-time-code"),
        errAbove && note("enrol-note"),
        button("enrol", "Create passkey"),
        !errAbove && note("enrol-note"),
        /* @__PURE__ */ a3("div", { class: "alt", children: [
          /* @__PURE__ */ a3("p", { children: "Already set up?" }),
          /* @__PURE__ */ a3(Btn, { id: "to-login", onClick: () => {
            setEnrol(false);
            setP(REST);
            at3("name");
          }, children: "Back to sign in" })
        ] })
      ] })
    ] });
  }

  // src/app.tsx
  function Sync() {
    const state = S2.sync, down = DOWN[S2.stale && S2.stale.down || "other"];
    return /* @__PURE__ */ a3(
      "button",
      {
        type: "button",
        class: "sync" + (state === "done" ? " is-fresh" : ""),
        id: "sync",
        "data-state": state === "done" ? "live" : state,
        hidden: S2.phase !== "app",
        "aria-busy": state === "busy" ? "true" : void 0,
        "aria-label": state === "busy" ? "Updating the lists" : state === "stale" ? `${down[1]} The lists are old. Update now` : "Up to date: everything here updates by itself. Update now",
        onClick: () => refresh({ manual: true }),
        children: [
          /* @__PURE__ */ a3("span", { class: "sync-dot", "aria-hidden": "true" }),
          /* @__PURE__ */ a3("span", { id: "sync-text", children: state === "busy" ? "Updating" : state === "done" ? "Updated" : state === "stale" ? down[0] : "Up to date" })
        ]
      }
    );
  }
  var TABS = [["now", "Home", "live"], ["history", "History", "clock"], ["settings", "Settings", "settings"]];
  function Nav({ at: at3 }) {
    const n2 = S2.lists.need.length;
    return /* @__PURE__ */ a3("nav", { id: "nav", class: "nav", "aria-label": "Sections", "data-at": TABS.findIndex(([v3]) => v3 === at3), hidden: S2.phase !== "app", children: [
      /* @__PURE__ */ a3("span", { class: "nav-ind", "aria-hidden": "true" }),
      TABS.map(([v3, title, sign]) => /* @__PURE__ */ a3("a", { href: "#" + v3, id: "nav-" + v3, "aria-current": v3 === at3 ? "page" : void 0, "aria-label": v3 !== "now" ? void 0 : n2 ? `Home, ${n2} ${n2 === 1 ? "request needs" : "requests need"} you` : "Home", children: [
        /* @__PURE__ */ a3(Icon, { name: sign }),
        /* @__PURE__ */ a3("span", { class: "nav-t", children: title }),
        v3 === "now" && /* @__PURE__ */ a3("span", { class: "nav-n" + (S2.bumped ? " is-bump" : ""), id: "nav-n", hidden: !n2, children: n2 || "" }, n2)
      ] })),
      /* @__PURE__ */ a3(Dock, { at: "nav" })
    ] });
  }
  function App() {
    const app = S2.phase === "app", view = app ? S2.view : "", side = app ? sideView() : null;
    const section = (v3, labelled, content) => {
      const on2 = v3 === view || v3 === side;
      return /* @__PURE__ */ a3("section", { id: "view-" + v3, class: "view" + (v3 === side ? " is-side" : v3 === view && S2.motion ? " is-in" + (S2.motion.back ? " is-back" : "") : ""), "aria-labelledby": labelled, hidden: !on2, children: on2 && content() });
    };
    return /* @__PURE__ */ a3($, { children: [
      /* @__PURE__ */ a3("a", { class: "skip", href: "#main", children: "Skip to content" }),
      /* @__PURE__ */ a3("div", { class: "frame", children: /* @__PURE__ */ a3("div", { class: "shell", id: "shell", "data-view": view || (S2.phase === "signin" ? "signin" : "boot"), children: [
        /* @__PURE__ */ a3("header", { class: "mast", children: [
          /* @__PURE__ */ a3("p", { class: "wordmark", children: [
            /* @__PURE__ */ a3("span", { class: "wordmark-tick", "aria-hidden": "true" }),
            /* @__PURE__ */ a3("span", { class: "wordmark-name", children: "vibegrant" })
          ] }),
          /* @__PURE__ */ a3(Sync, {})
        ] }),
        /* @__PURE__ */ a3(Nav, { at: side || (view === "history" || view === "settings" ? view : "now") }),
        /* @__PURE__ */ a3("main", { id: "main", tabIndex: -1, "data-split": side ? "true" : void 0, "data-stale": S2.stale ? "true" : void 0, children: [
          (S2.phase === "boot" || S2.phase === "fail") && /* @__PURE__ */ a3("section", { id: "boot", class: "boot", "aria-live": "polite", children: [
            /* @__PURE__ */ a3("p", { id: "boot-text", class: "boot-text", hidden: !S2.bootSlow, children: "Opening vibegrant" }),
            S2.bootFail && /* @__PURE__ */ a3("div", { id: "boot-fail", children: [
              /* @__PURE__ */ a3("h1", { children: "vibegrant does not answer" }),
              /* @__PURE__ */ a3("p", { id: "boot-fail-text", children: S2.bootFail.text }),
              /* @__PURE__ */ a3("button", { type: "button", class: "btn primary", id: "boot-retry", onClick: boot, children: "Try again" }),
              /* @__PURE__ */ a3("details", { class: "raw", children: [
                /* @__PURE__ */ a3("summary", { children: "Technical detail" }),
                /* @__PURE__ */ a3("code", { id: "boot-fail-raw", children: S2.bootFail.raw })
              ] })
            ] })
          ] }),
          S2.phase === "signin" && /* @__PURE__ */ a3(SignIn, {}),
          /* @__PURE__ */ a3(Moves, { children: [
            section("now", "h-now", () => /* @__PURE__ */ a3(Home, { side: side === "now" })),
            section("request", "h-request", () => /* @__PURE__ */ a3(AccessView, { x: shown() })),
            section("give", "h-give", () => /* @__PURE__ */ a3(Chooser, {})),
            section("history", "h-history", () => /* @__PURE__ */ a3(History, {})),
            section("settings", "h-settings", () => /* @__PURE__ */ a3(Settings, {}))
          ] })
        ] })
      ] }) }),
      /* @__PURE__ */ a3(Legend, {}),
      /* @__PURE__ */ a3("p", { id: "say", class: "vh", role: "status", children: S2.say }),
      /* @__PURE__ */ a3(Dock, { at: "free" })
    ] });
  }

  // src/main.tsx
  var root = document.getElementById("root");
  onChange(() => {
    J(/* @__PURE__ */ a3(App, {}), root);
    measure();
  });
  window.addEventListener("resize", emit);
  wire();
  boot();
})();
