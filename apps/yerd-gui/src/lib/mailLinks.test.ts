import { describe, expect, it } from "vitest";

import {
  buildMailFrameDocument,
  declaresDarkScheme,
  eventTargetElement,
  findFragmentTarget,
  forceColorSchemeDeclarations,
  isLocalUrl,
  linkifyText,
  listRemoteContentUrls,
  mapRootSelectors,
  prepareHtmlBody,
  resolveExternalHref,
  resolveFrameLink,
  swapColorSchemeQueries,
  swapColorSchemeRules,
} from "./mailLinks";

describe("resolveExternalHref", () => {
  it("returns absolute http(s) URLs to open", () => {
    expect(resolveExternalHref("http://example.com")).toBe("http://example.com/");
    expect(resolveExternalHref("https://example.com/path?q=1#frag")).toBe(
      "https://example.com/path?q=1#frag",
    );
  });

  it("honours mailto and tel links", () => {
    expect(resolveExternalHref("mailto:hi@example.com")).toBe("mailto:hi@example.com");
    expect(resolveExternalHref("tel:+15551234567")).toBe("tel:+15551234567");
  });

  it("normalises scheme case and trims surrounding whitespace", () => {
    expect(resolveExternalHref("  HTTPS://Example.com  ")).toBe("https://example.com/");
  });

  it("ignores relative, protocol-relative, and in-page anchor links", () => {
    expect(resolveExternalHref("/dashboard")).toBeNull();
    expect(resolveExternalHref("../up")).toBeNull();
    expect(resolveExternalHref("//example.com")).toBeNull();
    expect(resolveExternalHref("#section")).toBeNull();
  });

  it("ignores unsupported and dangerous schemes", () => {
    expect(resolveExternalHref("javascript:alert(1)")).toBeNull();
    expect(resolveExternalHref("data:text/html,<h1>hi</h1>")).toBeNull();
    expect(resolveExternalHref("file:///etc/passwd")).toBeNull();
  });

  it("ignores empty, whitespace, and nullish input", () => {
    expect(resolveExternalHref("")).toBeNull();
    expect(resolveExternalHref("   ")).toBeNull();
    expect(resolveExternalHref(null)).toBeNull();
    expect(resolveExternalHref(undefined)).toBeNull();
  });
});

describe("resolveFrameLink", () => {
  function crossRealmDocument(): Document {
    const iframe = document.createElement("iframe");
    document.body.append(iframe);
    const doc = iframe.contentDocument;
    if (!doc) throw new Error("no iframe contentDocument");
    return doc;
  }

  function anchorWith(href: string, child?: string): Element {
    const doc = crossRealmDocument();
    const a = doc.createElement("a");
    a.setAttribute("href", href);
    if (child) a.innerHTML = child;
    doc.body.append(a);
    return a;
  }

  it("opens an external link when the click lands on the anchor itself", () => {
    expect(resolveFrameLink(anchorWith("https://example.com"))).toEqual({
      kind: "open",
      url: "https://example.com/",
    });
  });

  it("walks up from nested content (e.g. an image inside the link)", () => {
    const a = anchorWith("https://example.com", "<img alt='logo'>");
    expect(resolveFrameLink(a.querySelector("img"))).toEqual({
      kind: "open",
      url: "https://example.com/",
    });
  });

  it("walks up from a text node inside the link (the common click target)", () => {
    const a = anchorWith("https://msi-portal.test/materials");
    a.appendChild(a.ownerDocument.createTextNode("View all materials"));
    const text = a.firstChild;
    expect(text?.nodeType).toBe(Node.TEXT_NODE);
    expect(eventTargetElement(text)).toBe(a);
    expect(resolveFrameLink(text)).toEqual({
      kind: "open",
      url: "https://msi-portal.test/materials",
    });
  });

  it("lets same-document `#` anchors scroll", () => {
    expect(resolveFrameLink(anchorWith("#section"))).toEqual({ kind: "scroll", fragment: "section" });
    expect(resolveFrameLink(anchorWith("#"))).toEqual({ kind: "scroll", fragment: "" });
    expect(resolveFrameLink(anchorWith("#caf%C3%A9"))).toEqual({ kind: "scroll", fragment: "café" });
  });

  it("blocks in-frame navigation for relative and same-origin links", () => {
    expect(resolveFrameLink(anchorWith("/dashboard"))).toEqual({ kind: "block" });
    expect(resolveFrameLink(anchorWith("../up"))).toEqual({ kind: "block" });
    expect(resolveFrameLink(anchorWith(""))).toEqual({ kind: "block" });
    expect(resolveFrameLink(anchorWith("javascript:alert(1)"))).toEqual({ kind: "block" });
  });

  it("returns null when the click isn't on a link", () => {
    const doc = crossRealmDocument();
    const p = doc.createElement("p");
    doc.body.append(p);
    expect(resolveFrameLink(p)).toBeNull();
    expect(resolveFrameLink(null)).toBeNull();
  });

  it("opens via data-url from legacy plain-text linkify", () => {
    const doc = crossRealmDocument();
    const a = doc.createElement("a");
    a.setAttribute("href", "#");
    a.setAttribute("data-url", "https://example.com/");
    doc.body.append(a);
    expect(resolveFrameLink(a)).toEqual({
      kind: "open",
      url: "https://example.com/",
    });
  });

  it("opens via data-yerd-url when present", () => {
    const doc = crossRealmDocument();
    const a = doc.createElement("a");
    a.setAttribute("href", "#");
    a.setAttribute("data-yerd-url", "https://msi-portal.test/materials/share/abc");
    doc.body.append(a);
    expect(resolveFrameLink(a)).toEqual({
      kind: "open",
      url: "https://msi-portal.test/materials/share/abc",
    });
  });
});

describe("findFragmentTarget", () => {
  function root(html: string): HTMLElement {
    const div = document.createElement("div");
    div.innerHTML = html;
    return div;
  }

  it.each([
    ["an id", '<p id="top">x</p>', "top", "P"],
    ["an a[name] anchor", '<a name="legacy">x</a>', "legacy", "A"],
    ["an id with selector characters", '<p id="a.b[c]">x</p>', "a.b[c]", "P"],
  ])("finds %s", (_, html, fragment, tag) => {
    expect(findFragmentTarget(root(html), fragment)?.tagName).toBe(tag);
  });

  it.each([
    ["an empty fragment", '<p id="">x</p>', ""],
    ["a missing target", '<p id="top">x</p>', "bottom"],
    ["a name on a non-anchor", '<div name="n">x</div>', "n"],
  ])("returns null for %s", (_, html, fragment) => {
    expect(findFragmentTarget(root(html), fragment)).toBeNull();
  });
});

describe("buildMailFrameDocument", () => {
  it.each([
    [
      "the review payload",
      `<style><@import 'https://e/a';/style><@import 'https://e/b';form action='https://evil.example/phish'><@import 'https://e/c';input name=pw type=password><@import 'https://e/d';button>Verify</button></style>`,
    ],
    [
      "a payload that survives DOMPurify",
      `<style><@import 'https://e/a';/style><@import 'https://e/b';form action='https://evil.example/phish'><@import 'https://e/c';input name=pw type=password><@import 'https://e/d';button>Verify<@import 'https://e/e';/button><@import 'https://e/f';img src='https://track.example/p.gif'></style>`,
    ],
  ])("cannot be tricked into creating markup by removing a blocked @import (%s)", (_, payload) => {
    const { head, body } = buildMailFrameDocument(payload);
    const host = document.createElement("div");
    host.innerHTML = `${head}<div>${body}</div>`;
    expect(host.querySelectorAll("form, input, button, img, textarea, select")).toHaveLength(0);
    expect(head + body).not.toMatch(/<\/style[^>]*>[\s\S]*<\/style/i);
  });

  it("escapes < in style text so it can never close the element", () => {
    const { head } = buildMailFrameDocument(
      `<html><head><style>.a::after { content: "<@"; }</style></head><body></body></html>`,
      { loadRemoteContent: true },
    );
    expect(head).toContain('content: "\\3c @"');
  });

  it.each([
    [":host { position: fixed !important; }", ":not(*) { position: fixed !important; }"],
    [":host(.x) p { color: red; }", ":not(*)(.x) p { color: red; }"],
    [":host-context(body) { inset: 0; }", ":not(*)(.yerd-mail-body) { inset: 0; }"],
  ])("disables %s", (css, expected) => {
    const { head } = buildMailFrameDocument(`<html><head><style>${css}</style></head><body></body></html>`);
    expect(head).toContain(expected);
  });

  it("strips a remote background attribute but keeps a local one", () => {
    const { body } = buildMailFrameDocument(
      `<table background="https://track.example/p.gif"><tr><td background="https://shop.test/bg.png">x</td></tr></table>`,
      { localTld: "test" },
    );
    expect(body).not.toContain("track.example");
    expect(body).toContain('background="https://shop.test/bg.png"');
  });

  it("keeps a remote background attribute when loadRemoteContent is true", () => {
    const { body } = buildMailFrameDocument(`<table background="https://track.example/p.gif"><tr><td>x</td></tr></table>`, {
      loadRemoteContent: true,
    });
    expect(body).toContain("https://track.example/p.gif");
  });

  it("neutralizes remote image-set() string candidates", () => {
    const { head, body } = buildMailFrameDocument(`<html><head>
<style>.a { background-image: -webkit-image-set("https://track.example/a.png" 1x, "https://track.example/a2.png" 2x); }</style>
</head><body><div style='background-image: image-set("https://track.example/b.png" 1x)'></div>
<div style='background-image: image-set("https://shop.test/c.png" 1x)'></div></body></html>`, { localTld: "test" });
    expect(head).not.toContain("track.example");
    expect(body).not.toContain("track.example");
    expect(body).toContain("https://shop.test/c.png");
  });

  it("preserves inline head styles and strips remote stylesheet links by default", () => {
    const { head, body } = buildMailFrameDocument(`<!doctype html><html><head>
<style>.title { color: red; }</style>
<link rel="stylesheet" href="https://cdn.example.com/mail.css">
<meta http-equiv="refresh" content="0;url=https://evil.example">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'">
</head><body><p class="title">Hi</p></body></html>`);
    expect(head).toContain(".title { color: red; }");
    expect(head).not.toContain("cdn.example.com/mail.css");
    expect(head).not.toContain("refresh");
    expect(head).not.toContain("Content-Security-Policy");
    expect(body).toContain('class="title"');
  });

  it("keeps remote stylesheet links when loadRemoteContent is true", () => {
    const { head } = buildMailFrameDocument(
      `<!doctype html><html><head>
<link rel="stylesheet" href="https://cdn.example.com/mail.css">
</head><body></body></html>`,
      { loadRemoteContent: true },
    );
    expect(head).toContain('href="https://cdn.example.com/mail.css"');
  });

  it("stamps openable anchors, neutralizes href, and strips image maps", () => {
    const { body } = buildMailFrameDocument(
      `<map name="m"><area href="https://evil.example" shape="rect" coords="0,0,1,1"></map>
       <a href="https://ok.example">Ok</a>`,
    );
    expect(body).not.toContain("<map");
    expect(body).not.toContain("<area");
    expect(body).toContain('data-yerd-url="https://ok.example/"');
    expect(body).toMatch(/href="#"/);
    expect(body).not.toContain('href="https://ok.example');
  });

  it("strips scripts, inline handlers, and javascript: URLs", () => {
    const { body } = buildMailFrameDocument(
      `<p onclick="alert(1)"><script>alert(1)</script><a href="javascript:alert(1)">x</a><a href="https://ok.example">Ok</a></p>`,
    );
    expect(body).not.toContain("<script");
    expect(body).not.toContain("onclick");
    expect(body).not.toContain("javascript:");
    expect(body).toContain('data-yerd-url="https://ok.example/"');
  });

  it("strips svg and math markup", () => {
    const { body } = buildMailFrameDocument(
      `<svg onload="alert(1)"><text>x</text></svg><math><mi>x</mi></math><p>Hi</p>`,
    );
    expect(body).not.toContain("<svg");
    expect(body).not.toContain("<math");
    expect(body).toContain("Hi");
  });

  it("strips remote images by default", () => {
    const { body } = buildMailFrameDocument(
      `<img src="https://cdn.example.com/logo.png" alt="logo">`,
    );
    expect(body).not.toContain("cdn.example.com/logo.png");
  });

  it("keeps remote images when loadRemoteContent is true", () => {
    const { body } = buildMailFrameDocument(
      `<img src="https://cdn.example.com/logo.png" alt="logo">`,
      { loadRemoteContent: true },
    );
    expect(body).toContain('src="https://cdn.example.com/logo.png"');
  });

  it("keeps local images and styles but strips remote ones without opt-in", () => {
    const { head, body } = buildMailFrameDocument(
      `<!doctype html><html><head>
<link rel="stylesheet" href="https://shop.test/mail.css">
<link rel="stylesheet" href="https://cdn.example.com/mail.css">
<style>.a { background: url(https://shop.test/a.png); } .b { background: url(https://cdn.example.com/b.png); }</style>
</head><body>
<img src="https://shop.test/storage/logo.png" alt="local">
<img src="http://localhost:8000/x.png" alt="loopback">
<img src="https://cdn.example.com/logo.png" alt="remote">
</body></html>`,
      { localTld: "test" },
    );
    expect(head).toContain('href="https://shop.test/mail.css"');
    expect(head).not.toContain("cdn.example.com/mail.css");
    expect(head).toContain("url(https://shop.test/a.png)");
    expect(head).not.toContain("cdn.example.com/b.png");
    expect(body).toContain('src="https://shop.test/storage/logo.png"');
    expect(body).toContain('src="http://localhost:8000/x.png"');
    expect(body).not.toContain("cdn.example.com/logo.png");
  });

  it("keeps cid and data images without opt-in", () => {
    const { body } = buildMailFrameDocument(
      `<img src="cid:logo@local" alt="cid"><img src="data:image/png;base64,abc" alt="data">`,
    );
    expect(body).toContain('src="cid:logo@local"');
    expect(body).toContain('src="data:image/png;base64,abc"');
  });

  it("neutralizes remote CSS url() without opt-in", () => {
    const { head, body } = buildMailFrameDocument(`<!doctype html><html><head>
<style>.bg { background: url(https://cdn.example.com/bg.png); }</style>
</head><body><div style="background-image: url('https://cdn.example.com/x.png')"></div></body></html>`);
    expect(head).not.toContain("cdn.example.com");
    expect(body).not.toContain("cdn.example.com");
  });

  it("neutralizes remote CSS url() smuggled behind a comment", () => {
    const { head } = buildMailFrameDocument(`<!doctype html><html><head>
<style>.bg { background: url(/* */"https://cdn.example.com/track.png"); }</style>
</head><body></body></html>`);
    expect(head).not.toContain("cdn.example.com");
  });

  it("strips string-form @import without opt-in", () => {
    const { head } = buildMailFrameDocument(`<!doctype html><html><head>
<style>@import "https://cdn.example.com/mail.css"; .ok { color: red; }</style>
</head><body></body></html>`);
    expect(head).not.toContain("cdn.example.com");
    expect(head).toContain(".ok { color: red; }");
  });

  it("keeps string-form @import when loadRemoteContent is true", () => {
    const { head } = buildMailFrameDocument(
      `<!doctype html><html><head>
<style>@import "https://cdn.example.com/mail.css";</style>
</head><body></body></html>`,
      { loadRemoteContent: true },
    );
    expect(head).toContain('@import "https://cdn.example.com/mail.css"');
  });

  it("drops non-stylesheet link tags", () => {
    const { head } = buildMailFrameDocument(`<!doctype html><html><head>
<link rel="prefetch" href="https://evil.example/x">
<link rel="stylesheet" href="https://cdn.example.com/ok.css">
</head><body></body></html>`);
    expect(head).not.toContain("prefetch");
    expect(head).not.toContain("ok.css");
  });

  it("carries body background and spacing resets into bodyStyle", () => {
    const { bodyStyle } = buildMailFrameDocument(
      `<!doctype html><html><body style="background-color: #f4f4f7; margin: 0; padding: 0; color: #52525b;"><p>Hi</p></body></html>`,
    );
    expect(bodyStyle).toContain("background-color: rgb(244, 244, 247)");
    expect(bodyStyle).toContain("margin: 0");
    expect(bodyStyle).toContain("padding: 0");
    expect(bodyStyle).toContain("color: rgb(82, 82, 91)");
  });

  it("falls back to the bgcolor attribute when body has no inline background", () => {
    const { bodyStyle } = buildMailFrameDocument(
      `<!doctype html><html><body bgcolor="#eeeeee"><p>Hi</p></body></html>`,
    );
    expect(bodyStyle).toContain("background-color: rgb(238, 238, 238)");
  });

  it("drops body declarations that could escape the viewer pane", () => {
    const { bodyStyle } = buildMailFrameDocument(
      `<!doctype html><html><body style="position: fixed; top: 0; z-index: 9999; width: 100%; height: 100%; background: #fff;"><p>Hi</p></body></html>`,
    );
    expect(bodyStyle).not.toContain("position");
    expect(bodyStyle).not.toContain("z-index");
    expect(bodyStyle).not.toContain("top");
    expect(bodyStyle).not.toContain("width");
    expect(bodyStyle).not.toContain("height");
    expect(bodyStyle).toContain("background");
  });

  it("returns an empty bodyStyle when the message styles nothing", () => {
    const { bodyStyle } = buildMailFrameDocument(
      `<!doctype html><html><body><p>Hi</p></body></html>`,
    );
    expect(bodyStyle).toBe("");
  });
});

describe("listRemoteContentUrls", () => {
  it("lists remote stylesheets, images, and CSS urls without loading them", () => {
    const refs = listRemoteContentUrls(`<!doctype html><html><head>
<link rel="stylesheet" href="https://cdn.example.com/mail.css">
<style>@import "https://cdn.example.com/imported.css"; .bg { background: url(https://cdn.example.com/bg.png); }</style>
</head><body>
<img src="https://cdn.example.com/logo.png" alt="logo">
<img src="cid:inline@local" alt="inline">
<div style="background-image: url('//cdn.example.com/x.png')"></div>
</body></html>`);
    expect(refs).toEqual([
      { url: "https://cdn.example.com/mail.css", kind: "stylesheet" },
      { url: "https://cdn.example.com/logo.png", kind: "image" },
      { url: "https://cdn.example.com/x.png", kind: "css-url" },
      { url: "https://cdn.example.com/imported.css", kind: "stylesheet" },
      { url: "https://cdn.example.com/bg.png", kind: "css-url" },
    ]);
  });

  it("dedupes the same URL used in multiple places", () => {
    const refs = listRemoteContentUrls(
      `<img src="https://cdn.example.com/logo.png"><img src="https://cdn.example.com/logo.png">`,
    );
    expect(refs).toEqual([
      { url: "https://cdn.example.com/logo.png", kind: "image" },
    ]);
  });

  it("leaves out local resources, which load without opting in", () => {
    const refs = listRemoteContentUrls(
      `<img src="https://shop.test/logo.png"><img src="//127.0.0.1/x.png"><img src="https://cdn.example.com/logo.png">`,
      "test",
    );
    expect(refs).toEqual([{ url: "https://cdn.example.com/logo.png", kind: "image" }]);
  });

  it("lists background attributes and image-set() candidates", () => {
    const refs = listRemoteContentUrls(
      `<style>.a { background-image: image-set("https://cdn.example.com/a.png" 1x, url(https://cdn.example.com/a2.png) 2x); }</style>
<table background="https://cdn.example.com/bg.gif"><tr><td background="https://shop.test/l.png">x</td></tr></table>`,
      "test",
    );
    expect(refs).toEqual([
      { url: "https://cdn.example.com/bg.gif", kind: "image" },
      { url: "https://cdn.example.com/a.png", kind: "css-url" },
      { url: "https://cdn.example.com/a2.png", kind: "css-url" },
    ]);
  });

  it("returns an empty list when there is no remote content", () => {
    expect(listRemoteContentUrls(`<p>Hi <img src="cid:x"></p>`)).toEqual([]);
  });
});

describe("isLocalUrl", () => {
  it.each([
    ["https://shop.test/logo.png", "test", true],
    ["https://api.shop.test/logo.png", "test", true],
    ["https://SHOP.TEST./logo.png", "test", true],
    ["//shop.test/logo.png", "test", true],
    ["https://shop.dev.local/x.png", "dev.local", true],
    ["http://localhost:8000/x.png", undefined, true],
    ["http://app.localhost/x.png", undefined, true],
    ["http://127.0.0.1/x.png", undefined, true],
    ["http://[::1]/x.png", undefined, true],
    ["https://shop.test/logo.png", undefined, false],
    ["https://test.example.com/x.png", "test", false],
    ["https://shoptest/x.png", "test", false],
    ["https://cdn.example.com/x.png", "test", false],
    ["not a url", "test", false],
  ])("%s on tld %s is local: %s", (url, tld, local) => {
    expect(isLocalUrl(url, tld)).toBe(local);
  });
});

describe("prepareHtmlBody", () => {
  it("stamps openable anchors with data-yerd-url and neutralizes href", () => {
    const out = prepareHtmlBody(
      `<p><a href="https://msi-portal.test/download">Download</a></p>`,
    );
    expect(out).toContain('data-yerd-url="https://msi-portal.test/download"');
    expect(out).toMatch(/href="#"/);
    expect(out).not.toContain('href="https://msi-portal.test/download"');
  });

  it("leaves non-openable anchors alone", () => {
    const out = prepareHtmlBody(`<a href="#section">Jump</a>`);
    expect(out).not.toContain("data-yerd-url");
    expect(out).toContain('href="#section"');
  });

  it("strips scripts and inline handlers before stamping", () => {
    const out = prepareHtmlBody(
      `<p onclick="alert(1)"><script>alert(1)</script><a href="https://ok.example">Ok</a></p>`,
    );
    expect(out).not.toContain("<script");
    expect(out).not.toContain("onclick");
    expect(out).toContain('data-yerd-url="https://ok.example/"');
  });

  it("strips image maps so area hrefs cannot navigate", () => {
    const out = prepareHtmlBody(
      `<img usemap="#m" src="https://example.com/x.png"><map name="m"><area href="https://evil.example" shape="rect" coords="0,0,10,10"></map>`,
    );
    expect(out).not.toContain("<map");
    expect(out).not.toContain("<area");
    expect(out).not.toContain("example.com/x.png");
  });
});

describe("linkifyText", () => {
  it("wraps http/https URLs in anchor tags", () => {
    const out = linkifyText("Visit https://example.com for details.");
    expect(out).toContain("<a ");
    expect(out).toContain('data-yerd-url="https://example.com/"');
    expect(out).toContain("Visit");
    expect(out).toContain("for details.");
  });

  it("wraps mailto links in anchor tags", () => {
    const out = linkifyText("Email us at mailto:hi@example.com please.");
    expect(out).toContain('data-yerd-url="mailto:hi@example.com"');
  });

  it("HTML-escapes message content before linkifying", () => {
    const out = linkifyText("<script>alert(1)</script> https://safe.example.com");
    expect(out).toContain("&lt;script&gt;");
    expect(out).not.toContain("<script>");
    expect(out).toContain('data-yerd-url="https://safe.example.com/"');
  });

  it("does not linkify javascript: or data: URLs", () => {
    const out = linkifyText("Bad: javascript:alert(1) and data:text/html,hi");
    expect(out).not.toContain("<a ");
  });

  it("strips trailing punctuation from URLs", () => {
    const out = linkifyText("See https://example.com/path.");
    expect(out.includes('data-yerd-url="https://example.com/path."')).toBe(false);
    expect(out).toContain('data-yerd-url="https://example.com/path"');
  });

  it("returns plain escaped text when there are no URLs", () => {
    const out = linkifyText("Hello & goodbye.");
    expect(out).toBe("Hello &amp; goodbye.");
    expect(out).not.toContain("<a ");
  });

  it("handles an empty string", () => {
    expect(linkifyText("")).toBe("");
  });

  it("does not let quote entities in a URL inject attributes", () => {
    const out = linkifyText(
      'Click https://example.test/x&quot;onmouseover=&quot;alert(1) here',
    );
    const doc = new DOMParser().parseFromString(out, "text/html");
    expect(doc.querySelector("[onmouseover]")).toBeNull();
    expect(doc.body.querySelectorAll("a")).toHaveLength(1);
    const anchor = doc.body.querySelector("a");
    expect(anchor?.getAttributeNames().sort()).toEqual(["class", "data-yerd-url", "href"]);
    expect(anchor?.getAttribute("href")).toBe("#");
  });
});

describe("mapRootSelectors", () => {
  it.each([
    ["body{margin:0}", ".yerd-mail-body{margin:0}"],
    ["html{background:#000}", ".yerd-mail-body{background:#000}"],
    [":root{color-scheme:light dark}", ".yerd-mail-body{color-scheme:light dark}"],
    ["html body .x{}", ".yerd-mail-body .x{}"],
    [":root > body{}", ".yerd-mail-body{}"],
    ["html, body{}", ".yerd-mail-body, .yerd-mail-body{}"],
    ["body.dark-mode{}", ".yerd-mail-body.dark-mode{}"],
    [
      "@media (prefers-color-scheme: dark){ body{background:#111} }",
      "@media (prefers-color-scheme: dark){ .yerd-mail-body{background:#111} }",
    ],
    ["@import url(x.css); body{}", "@import url(x.css); .yerd-mail-body{}"],
    ["html .x{}", ".yerd-mail-body .x{}"],
    ["/* body */ BODY{}", " .yerd-mail-body{}"],
  ])("maps %s", (css, expected) => {
    expect(mapRootSelectors(css)).toBe(expected);
  });

  it.each([
    "tbody td{}",
    ".body{}",
    "#body{}",
    "[body]{}",
    '[class="body"]{}',
    "[data-x='html']{}",
    ".body-foo{}",
    "x-body{}",
    'a{content:"body"}',
    "a{background:url(body.png)}",
    ":root-ish{}",
    "td[class=body]{}",
    "a[href$=html]{}",
    '[title="a]b body"]{}',
  ])("leaves %s unchanged", (css) => {
    expect(mapRootSelectors(css)).toBe(css);
  });
});

describe("swapColorSchemeQueries", () => {
  it.each([
    ["(prefers-color-scheme: dark)", "(prefers-color-scheme: light)"],
    ["(prefers-color-scheme: light)", "(prefers-color-scheme: dark)"],
    ["screen and (prefers-color-scheme:dark)", "screen and (prefers-color-scheme:light)"],
    ["not (prefers-color-scheme: dark)", "not (prefers-color-scheme: light)"],
    [
      "(prefers-color-scheme: dark), (prefers-color-scheme: light)",
      "(prefers-color-scheme: light), (prefers-color-scheme: dark)",
    ],
    ["(Prefers-Color-Scheme: DARK)", "(Prefers-Color-Scheme: light)"],
    ["(prefers-color-scheme)", "(prefers-color-scheme)"],
    ["screen and (max-width: 600px)", "screen and (max-width: 600px)"],
  ])("rewrites %s", (text, expected) => {
    expect(swapColorSchemeQueries(text)).toBe(expected);
  });
});

describe("swapColorSchemeRules", () => {
  it.each([
    ["@media (prefers-color-scheme: dark){p{color:#fff}}", "@media (prefers-color-scheme: light){p{color:#fff}}"],
    ['@import url(dark.css) (prefers-color-scheme: dark); p{}', '@import url(dark.css) (prefers-color-scheme: light); p{}'],
    [
      "@supports (color: red){@media (prefers-color-scheme: light){p{}}}",
      "@supports (color: red){@media (prefers-color-scheme: dark){p{}}}",
    ],
    ['p::before{content:"prefers-color-scheme: dark"}', 'p::before{content:"prefers-color-scheme: dark"}'],
    ["p{--x: prefers-color-scheme: dark}", "p{--x: prefers-color-scheme: dark}"],
  ])("rewrites %s", (css, expected) => {
    expect(swapColorSchemeRules(css)).toBe(expected);
  });
});

describe("forceColorSchemeDeclarations", () => {
  it.each([
    [":root{color-scheme: light dark;}", "dark", ":root{color-scheme: dark;}"],
    [":root{color-scheme: light dark}", "light", ":root{color-scheme: light}"],
    [":root{color-scheme: light dark !important;}", "dark", ":root{color-scheme: dark !important;}"],
    [":root{color-scheme: only light;}", "dark", ":root{color-scheme: only light;}"],
    [
      "@media (prefers-color-scheme: dark){a{color:red}}",
      "light",
      "@media (prefers-color-scheme: dark){a{color:red}}",
    ],
    ["@supports (color-scheme: dark){a{b:c}} p{color:red}", "dark", "@supports (color-scheme: dark){a{b:c}} p{color:red}"],
    [".color-scheme:hover{a:b}", "dark", ".color-scheme:hover{a:b}"],
    ["@media print{:root{color-scheme: light dark}}", "dark", "@media print{:root{color-scheme: dark}}"],
  ] as const)("rewrites %s to %s", (css, scheme, expected) => {
    expect(forceColorSchemeDeclarations(css, scheme)).toBe(expected);
  });

  it("rewrites a value padded with a long run of whitespace", () => {
    const padding = " ".repeat(80_000);
    expect(forceColorSchemeDeclarations(`a{color-scheme: light${padding}x}`, "dark")).toBe(`a{color-scheme: dark}`);
    expect(forceColorSchemeDeclarations(`a{color-scheme: light dark${padding}}`, "dark")).toBe(
      `a{color-scheme: dark${padding}}`,
    );
  });
});

describe("declaresDarkScheme", () => {
  it.each([
    ["@media (prefers-color-scheme: dark){a{color:#fff}}", true],
    [":root{color-scheme: light dark}", true],
    [":root{color-scheme: light}", false],
    ["a{color:red}", false],
    ["@supports (color-scheme: dark){a{b:c}}", false],
    [".color-scheme:dark{a:b}", false],
    ["/* @media (prefers-color-scheme: dark){a{color:#fff}} */ a{color:red}", false],
    ["/* :root{color-scheme: light dark} */ a{color:red}", false],
    ["@media not (prefers-color-scheme: light){body{background:#111}}", true],
    ["@media (prefers-color-scheme: light){p{display:none}}", false],
  ])("reads %s as %s", (css, expected) => {
    expect(declaresDarkScheme(css)).toBe(expected);
  });
});

describe("buildMailFrameDocument colour scheme", () => {
  const DARK_RULE = "<style>@media (prefers-color-scheme: dark){body{background:#111}}</style><p>Hi</p>";

  it("leaves the media query as authored in Auto but still maps body", () => {
    const { head } = buildMailFrameDocument(DARK_RULE);
    expect(head).toContain("prefers-color-scheme: dark");
    expect(head).toContain(".yerd-mail-body{background:#111}");
  });

  it.each([
    ["dark", false, "light"],
    ["dark", true, "dark"],
    ["light", true, "light"],
    ["light", false, "dark"],
  ] as const)("forces %s on a host where dark is %s", (previewScheme, hostDark, expected) => {
    const { head } = buildMailFrameDocument(DARK_RULE, { previewScheme, hostDark });
    expect(head).toContain(`prefers-color-scheme: ${expected}`);
  });

  it.each([
    ["dark", false, "light"],
    ["dark", true, "dark"],
    ["light", true, "light"],
    ["light", false, "dark"],
  ] as const)("swaps a style media attribute when forcing %s with host dark %s", (previewScheme, hostDark, expected) => {
    const { head } = buildMailFrameDocument(
      '<html><head><style media="(prefers-color-scheme: dark)">p{color:#fff}</style></head><body></body></html>',
      { previewScheme, hostDark },
    );
    expect(head).toContain(`media="(prefers-color-scheme: ${expected})"`);
  });

  it("rewrites color-scheme in style blocks but not inline styles", () => {
    const { head, body } = buildMailFrameDocument(
      '<html><head><style>:root{color-scheme: light dark}</style></head><body><div style="color-scheme: light dark">x</div></body></html>',
      { previewScheme: "dark", hostDark: false },
    );
    expect(head).toContain(".yerd-mail-body{color-scheme: dark}");
    expect(body).toContain('style="color-scheme: light dark"');
  });

  it.each([
    [DARK_RULE, true],
    ["<style>:root{color-scheme: light dark}</style><p>Hi</p>", true],
    ['<html><head><style media="(prefers-color-scheme: dark)">p{}</style></head><body></body></html>', true],
    ["<style>p{color:red}</style><p>Hi</p>", false],
  ])("reports declaresDark for %s", (html, expected) => {
    expect(buildMailFrameDocument(html).declaresDark).toBe(expected);
  });

  it.each([
    ["dark", false],
    ["light", true],
  ] as const)("leaves a light-only mail's queries as authored when forcing %s with host dark %s", (previewScheme, hostDark) => {
    const { head } = buildMailFrameDocument(
      '<html><head><style>@media(prefers-color-scheme:light){p{display:none}}</style><style media="(prefers-color-scheme: light)">p{}</style></head><body></body></html>',
      { previewScheme, hostDark },
    );
    expect(head).toContain("@media(prefers-color-scheme:light)");
    expect(head).toContain('media="(prefers-color-scheme: light)"');
    expect(head).not.toContain("prefers-color-scheme: dark");
    expect(head).not.toContain("prefers-color-scheme:dark");
  });

  it.each([true, false])("ignores a commented-out dark block with loadRemoteContent %s", (loadRemoteContent) => {
    const html = "<style>/* @media (prefers-color-scheme: dark){body{background:#111}} */ p{color:red}</style><p>Hi</p>";
    expect(buildMailFrameDocument(html, { loadRemoteContent }).declaresDark).toBe(false);
  });

  it.each([
    ["dark", false],
    ["light", true],
  ] as const)("keeps color-scheme as authored when forcing %s on a mail without dark styles", (previewScheme, hostDark) => {
    const { head } = buildMailFrameDocument(
      "<html><head><style>:root{color-scheme: light}</style></head><body></body></html>",
      { previewScheme, hostDark },
    );
    expect(head).toContain(".yerd-mail-body{color-scheme: light}");
  });

  it.each([
    ['<body class="bg-page" style="background-color:#F6F7F9"><p>Hi</p></body>', ["bg-page"]],
    ["<body><p>Hi</p></body>", []],
    ['<body class="dark:bg-gray-900 bg-white sm:p-0 w-1/2"><p>Hi</p></body>', ["dark:bg-gray-900", "bg-white", "sm:p-0", "w-1/2"]],
  ])("collects the body classes of %s", (html, expected) => {
    expect(buildMailFrameDocument(html).bodyClass).toEqual(expected);
  });

  it("still escapes < after the rewrite", () => {
    const { head } = buildMailFrameDocument(
      '<html><head><style>body::after{content:"<"}</style></head><body></body></html>',
      { previewScheme: "dark", hostDark: false },
    );
    expect(head).toContain('.yerd-mail-body::after{content:"\\3c "}');
  });
});
