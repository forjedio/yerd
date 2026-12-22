import DOMPurify from "isomorphic-dompurify";
import type { Config } from "dompurify";

/** Schemes a captured email may link to that we route to the OS browser (or the
 *  OS handler, for mailto/tel). Everything else - relative paths, in-page `#`
 *  anchors, `javascript:`, `data:`, `file:` - is ignored so a message can never
 *  drive navigation anywhere but a real external target the user chose. */
const OPENABLE_SCHEMES = new Set(["http:", "https:", "mailto:", "tel:"]);

// ── plain-text URL linkification ──────────────────────────────────────────

/**
 * URL pattern that matches http/https/mailto/tel links in plain text. Stops at
 * whitespace and common trailing punctuation (`.`, `,`, `)`, `]`, `>`, `"`,
 * `'`) that are unlikely to be part of the URL itself.
 */
const URL_PATTERN =
  /(?:https?:\/\/|mailto:|tel:)[^\s"'<>)\]]+(?<![.,)])/g;

/**
 * Convert URLs in a plain-text email body into clickable `<a>` tags for
 * `v-html`. Anchors are built with DOM APIs (`textContent` / `.href` /
 * `dataset`) so message content cannot inject attributes via entity decoding
 * (e.g. `&quot;` inside a matched URL). Non-URL text is appended as text
 * nodes and therefore HTML-escaped by the browser when serialised.
 *
 * Only URLs that pass {@link resolveExternalHref} become links. Each anchor
 * carries `data-yerd-url` with the validated URL; `href` is `#` so navigation
 * cannot bypass the click handler.
 */
export function linkifyText(text: string): string {
  const container = document.createElement("div");
  let offset = 0;
  for (const match of text.matchAll(URL_PATTERN)) {
    const raw = match[0];
    const index = match.index ?? 0;
    if (index > offset) {
      container.append(document.createTextNode(text.slice(offset, index)));
    }
    const url = resolveExternalHref(raw);
    if (url) {
      const anchor = document.createElement("a");
      anchor.href = "#";
      anchor.dataset.yerdUrl = url;
      anchor.className = "text-brand underline cursor-pointer";
      anchor.textContent = raw;
      container.append(anchor);
    } else {
      container.append(document.createTextNode(raw));
    }
    offset = index + raw.length;
  }
  if (offset < text.length) {
    container.append(document.createTextNode(text.slice(offset)));
  }
  return container.innerHTML;
}

/**
 * Decide what a clicked link in an email body should open. Returns the absolute
 * URL to hand to the OS (via the opener plugin), or `null` when the link should
 * be ignored.
 *
 * Only absolute URLs in {@link OPENABLE_SCHEMES} are honoured. Relative hrefs,
 * bare `#` anchors, and malformed values all fail `new URL()` (we pass no base
 * on purpose, so nothing resolves against the app's own origin) and return
 * `null`; `javascript:`/`data:`/`file:` parse but are not openable schemes.
 */
export function resolveExternalHref(rawHref: string | null | undefined): string | null {
  if (!rawHref) return null;
  const href = rawHref.trim();
  if (!href) return null;
  let url: URL;
  try {
    url = new URL(href);
  } catch {
    return null;
  }
  return OPENABLE_SCHEMES.has(url.protocol) ? url.href : null;
}

/** What to do with a click on an `<a href>` inside the email body: `open` it in
 *  the OS browser, `scroll` the reader to a same-document `#fragment` (empty for
 *  a bare `#`), or `block` an in-document navigation the preview must never
 *  perform. The handler always cancels the default action: the app uses a hash
 *  router, so letting a `#` link through would navigate the app itself. */
export type FrameLinkAction =
  | { kind: "open"; url: string }
  | { kind: "scroll"; fragment: string }
  | { kind: "block" };

/** The decoded fragment of an in-page link (`#`, `#section`), or `null` when the
 *  href is not a same-document anchor. */
function inPageFragment(rawHref: string | null): string | null {
  const href = rawHref?.trim() ?? "";
  if (!href.startsWith("#")) return null;
  const raw = href.slice(1);
  try {
    return decodeURIComponent(raw);
  } catch {
    return raw;
  }
}

/**
 * The element a `#fragment` link points at inside the rendered mail: the first
 * element with that `id`, else an `<a name>` anchor (common in older templates).
 * Matched by attribute comparison rather than a selector so a fragment never
 * needs CSS escaping. Returns `null` for an empty fragment.
 */
export function findFragmentTarget(root: ParentNode, fragment: string): Element | null {
  if (!fragment) return null;
  const candidates = [...root.querySelectorAll("[id], a[name]")];
  return (
    candidates.find((el) => el.getAttribute("id") === fragment) ??
    candidates.find((el) => el.tagName === "A" && el.getAttribute("name") === fragment) ??
    null
  );
}

const NODE_TEXT = 3;

/**
 * Coerce an event target to an Element. Clicks on link text yield a Text node
 * (`NODE_TEXT`, no `closest`); climb to `parentElement` so we can still find
 * the `<a>`. Duck-typed for cross-realm targets where `instanceof` is
 * unreliable.
 */
export function eventTargetElement(target: EventTarget | null): Element | null {
  if (!target || typeof target !== "object") return null;
  const node = target as { nodeType?: number; parentElement?: Element | null; closest?: unknown };
  if (node.nodeType === NODE_TEXT) return node.parentElement ?? null;
  if (typeof node.closest === "function") return target as Element;
  return node.parentElement ?? null;
}

/**
 * Classify a click that landed on `target` inside an email body. Returns `null`
 * when the click isn't on a link (leave it alone); otherwise a
 * {@link FrameLinkAction}: openable schemes go to the OS browser, same-document
 * `#` anchors scroll the reader, and everything else is blocked.
 * Prefers `data-yerd-url` (stamped by {@link buildMailFrameDocument}) over the
 * visible `href`.
 */
export function resolveFrameLink(target: EventTarget | null): FrameLinkAction | null {
  const el = eventTargetElement(target);
  const anchor =
    el?.closest?.("a[href], a[data-yerd-url], a[data-url], area[href]") ?? null;
  if (!anchor) return null;
  const stamped =
    anchor.getAttribute("data-yerd-url") ?? anchor.getAttribute("data-url");
  const href = anchor.getAttribute("href");
  const url = resolveExternalHref(stamped) ?? resolveExternalHref(href);
  if (url) return { kind: "open", url };
  const fragment = inPageFragment(href);
  return fragment === null ? { kind: "block" } : { kind: "scroll", fragment };
}

/** DOMPurify config for captured HTML email (head + body). */
const MAIL_PURIFY_CONFIG: Config = {
  WHOLE_DOCUMENT: true,
  ADD_TAGS: ["link", "style", "meta", "head", "body", "html"],
  ADD_ATTR: ["target", "rel", "media", "type", "as", "crossorigin", "http-equiv", "content", "name", "charset"],
  FORBID_TAGS: [
    "script",
    "iframe",
    "object",
    "embed",
    "form",
    "input",
    "button",
    "textarea",
    "select",
    "option",
    "map",
    "area",
    "svg",
    "math",
    "base",
    "noscript",
    "template",
    "foreignObject",
    "video",
    "audio",
    "source",
    "track",
  ],
  // Allow data-* so we can stamp data-yerd-url after purify (and keep benign
  // email data attributes). Event handlers are still stripped by DOMPurify.
  ALLOW_DATA_ATTR: true,
};

/**
 * Drop non-stylesheet `<link>` nodes and dangerous `<meta http-equiv>` values
 * that DOMPurify may still allow when `meta` / `link` are on the allowlist.
 */
function filterHeadHazards(doc: Document): void {
  for (const link of [...doc.querySelectorAll("link")]) {
    const rel = link.getAttribute("rel")?.toLowerCase() ?? "";
    if (!rel.includes("stylesheet")) link.remove();
  }
  for (const meta of [...doc.querySelectorAll("meta")]) {
    const equiv = meta.getAttribute("http-equiv")?.toLowerCase() ?? "";
    if (
      equiv === "refresh" ||
      equiv === "set-cookie" ||
      equiv === "content-security-policy"
    ) {
      meta.remove();
    }
  }
}

/**
 * Stamp openable anchors with `data-yerd-url` and neutralize `href` to `#` so
 * default navigation cannot bypass the host click handler.
 */
function stampOpenableAnchors(root: ParentNode): void {
  for (const a of root.querySelectorAll("a[href]")) {
    const url = resolveExternalHref(a.getAttribute("href"));
    if (url) {
      a.setAttribute("data-yerd-url", url);
      a.setAttribute("href", "#");
    }
  }
}

/** Options for {@link buildMailFrameDocument}. */
export type BuildMailFrameOptions = {
  /**
   * When true, keep remote (`http`/`https`/`//`) stylesheets, images, and CSS
   * `url(...)` references. Default `false` so merely opening a message cannot
   * phone home (IP / read-receipt style tracking).
   */
  loadRemoteContent?: boolean;
  /**
   * Yerd's site TLD (e.g. `test`). Resources on that TLD, `localhost` or a
   * loopback address are served by this machine, so they load even while remote
   * content is blocked.
   */
  localTld?: string;
  /**
   * Force the message's own light or dark styles; absent means Auto (the
   * message follows the host). `prefers-color-scheme` features in `<style>` text
   * and `media` attributes are swapped when the forced scheme differs from
   * {@link hostDark}, and `color-scheme` declarations in `<style>` blocks are
   * rewritten to it. Rules inside external `<link>` / `@import` sheets cannot be
   * rewritten or mapped; only a `<link media>` attribute is swapped.
   */
  previewScheme?: MailColorScheme;
  /** Whether the host currently matches `(prefers-color-scheme: dark)`. Only
   *  consulted when {@link previewScheme} is set. */
  hostDark?: boolean;
};

/** The class of the reader's wrapper that stands in for the mail's `<body>`. */
export const MAIL_BODY_CLASS = "yerd-mail-body";

/** A colour scheme the reader can force on a message preview. */
export type MailColorScheme = "light" | "dark";

/** What {@link buildMailFrameDocument} hands the reader. */
export type MailFrameDocument = {
  /** Sanitized `<head>` markup (styles and stylesheet links). */
  head: string;
  /** Sanitized `<body>` markup. */
  body: string;
  /** Presentation-only declarations carried over from `<body>`. */
  bodyStyle: string;
  /**
   * The sanitized `<body>` class tokens. A shadow root has no `<body>`, so
   * class-based page rules (`.bg-page`) must land on the wrapper that stands in
   * for it, or the mail's page background never reaches the canvas.
   */
  bodyClass: string[];
  /** Whether the message's own CSS declares dark styles (see {@link declaresDarkScheme}). */
  declaresDark: boolean;
};

export type RemoteContentKind = "stylesheet" | "image" | "css-url";

/** A remote resource referenced by a captured HTML message. */
export type RemoteContentRef = {
  url: string;
  kind: RemoteContentKind;
};

function isRemoteHttpUrl(value: string | null | undefined): boolean {
  if (!value) return false;
  const trimmed = value.trim();
  if (!trimmed || trimmed.startsWith("data:") || trimmed.startsWith("cid:")) {
    return false;
  }
  if (trimmed.startsWith("//")) return true;
  try {
    const url = new URL(trimmed);
    return url.protocol === "http:" || url.protocol === "https:";
  } catch {
    return false;
  }
}

const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "[::1]"]);

/** Whether a remote URL points at this machine: a Yerd site on `localTld`, `localhost` or loopback. */
export function isLocalUrl(value: string, localTld?: string): boolean {
  try {
    const { hostname } = new URL(value.trim().startsWith("//") ? `https:${value.trim()}` : value.trim());
    const host = hostname.toLowerCase().replace(/\.$/, "");
    if (LOOPBACK_HOSTS.has(host) || host.endsWith(".localhost")) return true;
    const tld = localTld?.toLowerCase().replace(/^\.+|\.+$/g, "");
    return !!tld && (host === tld || host.endsWith(`.${tld}`));
  } catch {
    return false;
  }
}

/** A remote URL the viewer blocks until the user opts in: remote and not local. */
type BlockedUrl = (value: string | null | undefined) => boolean;

function blockedUrl(localTld?: string): BlockedUrl {
  return (value) => isRemoteHttpUrl(value) && !isLocalUrl(value!, localTld);
}

function normalizeRemoteUrl(raw: string): string {
  const trimmed = raw.trim();
  if (trimmed.startsWith("//")) {
    try {
      return new URL(`https:${trimmed}`).href;
    } catch {
      return trimmed;
    }
  }
  try {
    return new URL(trimmed).href;
  } catch {
    return trimmed;
  }
}

const CSS_URL_PATTERN = /url\s*\(\s*(['"]?)([^)'"]+)\1\s*\)/gi;
/** `image-set()` / `-webkit-image-set()`, whose candidates may be bare strings
 *  (no `url()`) that the url pattern never sees. One level of nested parens
 *  covers `url(...)` and `type(...)` candidates. */
const CSS_IMAGE_SET_PATTERN = /(?:-webkit-)?image-set\s*\(((?:[^()]|\([^()]*\))*)\)/gi;
const CSS_STRING_PATTERN = /(['"])(.*?)\1/g;
/** `:host`, `:host(...)` and `:host-context(...)`: mail CSS must not restyle the
 *  reader's shadow host. */
const CSS_HOST_PATTERN = /:host(?:-context)?\b/gi;
/** String or url() form: `@import "https://…"` / `@import url(https://…)`. */
const CSS_IMPORT_PATTERN =
  /@import\s+(?:url\s*\(\s*)?(['"]?)([^)'";\s]+)\1[^;]*;?/gi;

/**
 * Strip CSS block comments before scanning for remote references. A comment
 * embedded inside a `url(...)` or `@import` token otherwise splits it so the
 * regexes below skip it, letting a remote fetch slip past the opt-out. This
 * closes the common case; regex CSS handling stays best-effort.
 */
function stripCssComments(css: string): string {
  return css.replace(/\/\*[\s\S]*?\*\//g, "");
}

const ROOT_SELECTOR = String.raw`(?:(?<![\w\\.#[:\u00A0-\uFFFF-])(?:html|body)|(?<![\w\\:\u00A0-\uFFFF-]):root)(?![\w\u00A0-\uFFFF-])`;
const ROOT_SELECTOR_PATTERN = new RegExp(ROOT_SELECTOR, "gi");
/** `html body`, `:root > body`: the outer token collapses into `body`. */
const ROOT_CHAIN_PATTERN = new RegExp(
  String.raw`(?:(?<![\w\\.#[:\u00A0-\uFFFF-])html|(?<![\w\\:\u00A0-\uFFFF-]):root)(?:\s*>\s*|\s+)(?=body(?![\w\u00A0-\uFFFF-]))`,
  "gi",
);
/** Quoted strings and `[...]` attribute selectors, which selector mapping copies verbatim. */
const PRELUDE_SKIP_PATTERN =
  /("(?:[^"\\]|\\.)*"?|'(?:[^'\\]|\\.)*'?|\[(?:[^\]"']|"(?:[^"\\]|\\.)*"?|'(?:[^'\\]|\\.)*'?)*\]?)/;

function mapPrelude(prelude: string): string {
  if (prelude.trimStart().startsWith("@")) return prelude;
  return prelude
    .split(PRELUDE_SKIP_PATTERN)
    .map((part, index) =>
      index % 2 === 1
        ? part
        : part.replace(ROOT_CHAIN_PATTERN, "").replace(ROOT_SELECTOR_PATTERN, `.${MAIL_BODY_CLASS}`),
    )
    .join("");
}

/**
 * What a CSS segment is: a rule or at-rule `prelude` (ended by `{`), a
 * `declaration` inside a block, or `other` top-level text (an `@import`
 * statement, trailing whitespace).
 */
type CssSegmentKind = "prelude" | "declaration" | "other";

/**
 * Split comment-free CSS at `{`, `}` and `;` (outside quoted strings) and pass
 * each segment to `visit`, rebuilding the text from what it returns. A segment
 * is the text after the last `{`, `}` or `;`, so `@import url(x.css); body{}`
 * still yields `body` as a prelude. A `{` or `}` inside an unquoted declaration
 * value desyncs the scan; that only mis-maps rare mails.
 */
function rewriteCssSegments(css: string, visit: (segment: string, kind: CssSegmentKind) => string): string {
  const text = stripCssComments(css);
  let out = "";
  let start = 0;
  let index = 0;
  let depth = 0;
  while (index < text.length) {
    const ch = text.charAt(index);
    if (ch === '"' || ch === "'") {
      index = closingQuote(text, index);
      continue;
    }
    if (ch === "{" || ch === "}" || ch === ";") {
      const kind: CssSegmentKind = ch === "{" ? "prelude" : depth > 0 ? "declaration" : "other";
      out += visit(text.slice(start, index), kind) + ch;
      depth = ch === "{" ? depth + 1 : ch === "}" ? Math.max(0, depth - 1) : depth;
      start = index + 1;
    }
    index += 1;
  }
  return out + visit(text.slice(start), depth > 0 ? "declaration" : "other");
}

/**
 * Map the `html`, `body` and `:root` type selectors in rule preludes onto the
 * reader's wrapper, which stands in for the document in a shadow root where
 * those elements do not exist. At-rule preludes, declaration blocks, quoted
 * strings and `[...]` attribute selectors are copied verbatim. Tokens that
 * merely contain the word (`tbody`, `.body`, `#body`, `x-body`) are left
 * alone. Comments are stripped first.
 */
export function mapRootSelectors(css: string): string {
  return rewriteCssSegments(css, (segment, kind) => (kind === "prelude" ? mapPrelude(segment) : segment));
}

/** The index just past the string literal opening at `open` (or the end of `text`). */
function closingQuote(text: string, open: number): number {
  const quote = text.charAt(open);
  let index = open + 1;
  while (index < text.length) {
    const ch = text.charAt(index);
    if (ch === "\\") {
      index += 2;
      continue;
    }
    if (ch === quote) return index + 1;
    index += 1;
  }
  return text.length;
}

const COLOR_SCHEME_QUERY_PATTERN = /(prefers-color-scheme\s*:\s*)(dark|light)\b/gi;
const COLOR_SCHEME_DECL_PATTERN = /^(\s*color-scheme\s*:\s*)([\s\S]*)$/i;

/**
 * Swap `dark` and `light` in every `prefers-color-scheme` media feature, so a
 * host that matches one answer evaluates the message as if it matched the
 * other. Exact under `not`, compound queries and comma lists; the boolean form
 * `(prefers-color-scheme)` is untouched.
 */
export function swapColorSchemeQueries(text: string): string {
  return text.replace(COLOR_SCHEME_QUERY_PATTERN, (_full, prefix: string, value: string) =>
    `${prefix}${value.toLowerCase() === "dark" ? "light" : "dark"}`,
  );
}

/**
 * {@link swapColorSchemeQueries} over a stylesheet, limited to `@media` and
 * `@import` preludes so strings and declarations (`content: "…"`) keep the
 * text as authored. Comments are stripped.
 */
export function swapColorSchemeRules(css: string): string {
  return rewriteCssSegments(css, (segment) =>
    /^\s*@(?:media|import)\b/i.test(segment) ? swapColorSchemeQueries(segment) : segment,
  );
}

/**
 * Rewrite `color-scheme` declarations inside declaration blocks to `scheme`,
 * keeping `!important`. Values using `only` (`only light`) are the author
 * pinning a scheme and stay as written. Selectors and at-rule preludes
 * (`@supports (color-scheme: dark)`) are never touched. Comments are stripped.
 */
export function forceColorSchemeDeclarations(css: string, scheme: MailColorScheme): string {
  return rewriteCssSegments(css, (segment, kind) => {
    if (kind !== "declaration") return segment;
    const match = COLOR_SCHEME_DECL_PATTERN.exec(segment);
    if (!match) return segment;
    const prefix = match[1] ?? "";
    const value = match[2] ?? "";
    if (/\bonly\b/i.test(value)) return segment;
    const important = /!\s*important/i.test(value) ? " !important" : "";
    const trailing = value.slice(value.trimEnd().length);
    return `${prefix}${scheme}${important}${trailing}`;
  });
}

/**
 * Whether CSS declares dark styles: a `prefers-color-scheme: dark` or
 * `not (prefers-color-scheme: light)` query, or a `color-scheme` declaration
 * whose value includes `dark`. Comments are ignored.
 */
export function declaresDarkScheme(css: string): boolean {
  const text = stripCssComments(css);
  if (/prefers-color-scheme\s*:\s*dark\b/i.test(text)) return true;
  if (/\bnot\s*\(\s*prefers-color-scheme\s*:\s*light\s*\)/i.test(text)) return true;
  let found = false;
  rewriteCssSegments(css, (segment, kind) => {
    const value = kind === "declaration" ? COLOR_SCHEME_DECL_PATTERN.exec(segment)?.[2] : undefined;
    if (value && /\bdark\b/i.test(value)) found = true;
    return segment;
  });
  return found;
}

function imageSetStrings(inner: string): string[] {
  return [...inner.matchAll(CSS_STRING_PATTERN)].map((m) => m[2] ?? "");
}

/** Blank blocked `url(...)` / `@import` / `image-set()` references inside CSS text. */
function neutralizeRemoteCss(css: string, blocked: BlockedUrl): string {
  let out = stripCssComments(css).replace(CSS_IMPORT_PATTERN, (full, _q, raw: string) => {
    return blocked(raw) ? "" : full;
  });
  out = out.replace(CSS_IMAGE_SET_PATTERN, (full, inner: string) => {
    return imageSetStrings(inner).some((raw) => blocked(raw)) ? "none" : full;
  });
  out = out.replace(CSS_URL_PATTERN, (full, _q, raw: string) => {
    return blocked(raw) ? "none" : full;
  });
  return out;
}

function collectCssRemoteUrls(
  css: string,
  blocked: BlockedUrl,
  add: (url: string, kind: RemoteContentKind) => void,
): void {
  const cleaned = stripCssComments(css);
  for (const match of cleaned.matchAll(CSS_IMPORT_PATTERN)) {
    const raw = match[2];
    if (blocked(raw)) add(raw, "stylesheet");
  }
  for (const match of cleaned.matchAll(CSS_IMAGE_SET_PATTERN)) {
    for (const raw of imageSetStrings(match[1] ?? "")) {
      if (blocked(raw)) add(raw, "css-url");
    }
  }
  for (const match of cleaned.matchAll(CSS_URL_PATTERN)) {
    const raw = match[2];
    if (blocked(raw)) add(raw, "css-url");
  }
}

/**
 * Make `<style>` text safe to serialize and re-parse after we edited it. A
 * `<style>` body is raw text, so `innerHTML` writes it out unescaped; editing it
 * after DOMPurify (removing a blocked `@import`) could splice a `</style>` out
 * of harmless fragments and turn the rest into live markup when the reader
 * re-parses the string. CSS never needs a literal `<` outside strings, and
 * `\3c ` is its escape inside them, so escaping every `<` rules that out.
 * `:host` selectors are disabled too, so mail CSS cannot restyle the reader's
 * shadow host (the reader's containment covers anything this misses).
 */
function sealStyleText(css: string): string {
  return css.replace(/</g, "\\3c ").replace(CSS_HOST_PATTERN, ":not(*)");
}

function sealStyles(doc: Document): void {
  for (const styleEl of doc.querySelectorAll("style")) {
    const css = styleEl.textContent;
    if (css) styleEl.textContent = sealStyleText(css);
  }
}

/**
 * List remote (`http`/`https`/`//`) resources in captured HTML without loading
 * them, leaving out local ones (see {@link isLocalUrl}), which load anyway.
 * Dedupes by normalized URL. Used by the reader so the user can inspect what
 * would be fetched before opting in.
 */
export function listRemoteContentUrls(html: string, localTld?: string): RemoteContentRef[] {
  const blocked = blockedUrl(localTld);
  const cleaned = DOMPurify.sanitize(html, MAIL_PURIFY_CONFIG);
  const doc = new DOMParser().parseFromString(cleaned, "text/html");
  filterHeadHazards(doc);
  const seen = new Set<string>();
  const out: RemoteContentRef[] = [];

  const add = (raw: string, kind: RemoteContentKind): void => {
    const url = normalizeRemoteUrl(raw);
    if (seen.has(url)) return;
    seen.add(url);
    out.push({ url, kind });
  };

  for (const link of doc.querySelectorAll("link[href]")) {
    const href = link.getAttribute("href");
    if (blocked(href)) add(href!, "stylesheet");
  }
  for (const el of doc.querySelectorAll("[background]")) {
    const background = el.getAttribute("background");
    if (blocked(background)) add(background!, "image");
  }
  for (const img of doc.querySelectorAll("img")) {
    const src = img.getAttribute("src");
    if (blocked(src)) add(src!, "image");
    const srcset = img.getAttribute("srcset");
    if (srcset) {
      for (const part of srcset.split(",")) {
        const candidate = part.trim().split(/\s+/)[0];
        if (blocked(candidate)) add(candidate, "image");
      }
    }
  }
  for (const el of doc.querySelectorAll("[style]")) {
    collectCssRemoteUrls(el.getAttribute("style") ?? "", blocked, add);
  }
  for (const styleEl of doc.querySelectorAll("style")) {
    collectCssRemoteUrls(styleEl.textContent ?? "", blocked, add);
  }
  return out;
}

/**
 * Remove sender-controlled remote resources so viewing mail does not fetch
 * them until the user opts in via {@link BuildMailFrameOptions.loadRemoteContent}.
 * Local resources (see {@link isLocalUrl}) are kept.
 */
function stripRemoteResources(doc: Document, blocked: BlockedUrl): void {
  for (const link of [...doc.querySelectorAll("link[href]")]) {
    if (blocked(link.getAttribute("href"))) link.remove();
  }
  for (const el of [...doc.querySelectorAll("[background]")]) {
    if (blocked(el.getAttribute("background"))) el.removeAttribute("background");
  }
  for (const img of [...doc.querySelectorAll("img")]) {
    if (blocked(img.getAttribute("src"))) {
      img.removeAttribute("src");
    }
    const srcset = img.getAttribute("srcset");
    if (srcset && srcset.split(",").some((part) => blocked(part.trim().split(/\s+/)[0]))) {
      img.removeAttribute("srcset");
    }
  }
  for (const el of [...doc.querySelectorAll("[style]")]) {
    const style = el.getAttribute("style");
    if (!style) continue;
    el.setAttribute("style", neutralizeRemoteCss(style, blocked));
  }
  for (const styleEl of [...doc.querySelectorAll("style")]) {
    const css = styleEl.textContent;
    if (!css) continue;
    styleEl.textContent = neutralizeRemoteCss(css, blocked);
  }
}

/**
 * Presentation-only declarations carried over from `<body>`. Deliberately
 * excludes positioning and sizing so a captured message cannot lay itself over
 * the surrounding app chrome.
 */
const BODY_STYLE_ALLOWLIST = [
  "background",
  "color",
  "font",
  "margin",
  "padding",
  "line-height",
  "text-align",
  "letter-spacing",
  "word-spacing",
  "direction",
];

/**
 * Read the sanitized `<body>` presentation so a Shadow DOM host can stand in
 * for the document canvas. Mail templates put their page background and reset
 * (`margin: 0`) on `<body>`; without this the wrapper ignores both and the
 * message ends up framed in the host's own background.
 */
function bodyPresentationStyle(doc: Document): string {
  const body = doc.body;
  if (!body) return "";
  const decl = body.style;
  const bgcolor = body.getAttribute("bgcolor")?.trim();
  if (bgcolor && !decl.getPropertyValue("background-color")) {
    decl.setProperty("background-color", bgcolor);
  }
  const parts: string[] = [];
  for (let index = 0; index < decl.length; index += 1) {
    const name = decl.item(index);
    if (!name) continue;
    const allowed = BODY_STYLE_ALLOWLIST.some(
      (prop) => name === prop || name.startsWith(`${prop}-`),
    );
    if (!allowed) continue;
    const value = decl.getPropertyValue(name);
    if (!value) continue;
    const priority = decl.getPropertyPriority(name);
    parts.push(`${name}: ${value}${priority ? ` !${priority}` : ""}`);
  }
  return parts.join("; ");
}

/**
 * Sanitize a captured HTML email with DOMPurify and stamp openable anchors.
 * Preserves inline `<style>` blocks, sealed so no CSS edit can create markup
 * (see {@link sealStyleText}). Remote stylesheets, images, and CSS URLs
 * are stripped unless `loadRemoteContent` is true; local ones always stay.
 */
export function buildMailFrameDocument(
  html: string,
  options: BuildMailFrameOptions = {},
): MailFrameDocument {
  const cleaned = DOMPurify.sanitize(html, MAIL_PURIFY_CONFIG);
  const doc = new DOMParser().parseFromString(cleaned, "text/html");
  filterHeadHazards(doc);
  if (!options.loadRemoteContent) stripRemoteResources(doc, blockedUrl(options.localTld));
  const declaresDark = documentDeclaresDark(doc);
  applyColorScheme(doc, options, declaresDark);
  sealStyles(doc);
  stampOpenableAnchors(doc);
  return {
    head: doc.head?.innerHTML ?? "",
    body: doc.body?.innerHTML ?? "",
    bodyStyle: bodyPresentationStyle(doc),
    bodyClass: bodyClassTokens(doc),
    declaresDark,
  };
}

function documentDeclaresDark(doc: Document): boolean {
  const styles = [...doc.querySelectorAll("style")].some((el) => declaresDarkScheme(el.textContent ?? ""));
  const media = [...doc.querySelectorAll("style[media], link[media]")].some((el) =>
    declaresDarkScheme(el.getAttribute("media") ?? ""),
  );
  return styles || media;
}

/**
 * Map root selectors onto the wrapper, then force the preview scheme. The
 * `prefers-color-scheme` swap only runs when the forced scheme differs from the
 * host's, since the shadow root's media queries evaluate against the host.
 * Both the swap and the `color-scheme` rewrite only run for a mail that
 * declares dark styles: a light-only mail keeps its own scheme in every mode.
 */
function applyColorScheme(doc: Document, options: BuildMailFrameOptions, declaresDark: boolean): void {
  const scheme = options.previewScheme;
  const swap = declaresDark && scheme !== undefined && (scheme === "dark") !== (options.hostDark ?? false);
  for (const styleEl of doc.querySelectorAll("style")) {
    let css = mapRootSelectors(styleEl.textContent ?? "");
    if (scheme && declaresDark) css = forceColorSchemeDeclarations(css, scheme);
    if (swap) css = swapColorSchemeRules(css);
    styleEl.textContent = css;
  }
  if (!swap) return;
  for (const el of doc.querySelectorAll("style[media], link[media]")) {
    el.setAttribute("media", swapColorSchemeQueries(el.getAttribute("media") ?? ""));
  }
}

function bodyClassTokens(doc: Document): string[] {
  return [...(doc.body?.classList ?? [])].filter((token) => token.length > 0);
}

/**
 * Strip executable / navigable hazards from captured HTML (body fragment).
 * Prefer {@link buildMailFrameDocument} when head styles must survive.
 */
export function sanitizeMailHtml(html: string): string {
  return buildMailFrameDocument(html).body;
}

/**
 * Stamp openable `<a href>` tags with `data-yerd-url` (body HTML only).
 * @deprecated Prefer {@link buildMailFrameDocument} for the mail viewer.
 */
export function prepareHtmlBody(html: string): string {
  return buildMailFrameDocument(`<body>${html}</body>`).body;
}
