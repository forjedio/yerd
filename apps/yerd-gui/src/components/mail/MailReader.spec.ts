import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const invokeMock = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

const openUrl = vi.fn();
const openPath = vi.fn();
vi.mock("@tauri-apps/plugin-opener", () => ({
  openUrl: (...args: unknown[]) => openUrl(...args),
  openPath: (...args: unknown[]) => openPath(...args),
}));

import MailReader from "./MailReader.vue";
import { useToast } from "@/composables/useToast";
import type { MailDetail } from "@/ipc/types";

const NOW = new Date(2026, 10, 19, 15, 0).getTime() / 1000;

function detail(overrides: Partial<MailDetail> = {}): MailDetail {
  return {
    id: "m1",
    from: "Codestash <hello@codestash.test>",
    to: ["sam@codestash.test"],
    subject: "Reset Password Notification",
    date_epoch: new Date(2026, 10, 19, 14, 32).getTime() / 1000,
    headers: [
      { name: "Message-ID", value: "<a91f@codestash.test>" },
      { name: "X-Mailer", value: "Symfony Mailer" },
    ],
    html_body: '<p id="sentinel">Hello!</p><img src="https://codestash.test/img/logo.png">',
    text_body: "Hello! Visit https://codestash.test/reset",
    ...overrides,
  };
}

const TEXT_ONLY = detail({ id: "m2", html_body: null, subject: "Plain" });
const DARK_CSS = detail({
  html_body: "<style>@media (prefers-color-scheme: dark){body{background:#111}p{color:#fff}}</style><p>Hi</p>",
});
const BILLET =
  '<style>@media (prefers-color-scheme: dark){.bg-page{background-color:#0E1522!important}}</style><body class="bg-page" style="margin:0;padding:0;background-color:#F6F7F9"><table class="bg-page"><tr><td>Hi</td></tr></table></body>';

const Pass = { template: "<div><slot /></div>" };
const mounted: VueWrapper[] = [];

async function mountReader(props: Record<string, unknown> = {}) {
  const wrapper = mount(MailReader, {
    attachTo: document.body,
    props: { detail: detail(), loading: false, now: NOW, deleting: false, ...props },
    global: { stubs: { AlertDialogPortal: Pass } },
  });
  mounted.push(wrapper);
  await flushPromises();
  return wrapper;
}

type Reader = Awaited<ReturnType<typeof mountReader>>;

function shadowHtml(w: Reader): string {
  return (w.get('[data-testid="reader-html"]').element as HTMLElement).shadowRoot?.innerHTML ?? "";
}

function tab(w: Reader, name: string) {
  const t = w.findAll('[role="tab"]').find((b) => b.text() === name);
  if (!t) throw new Error(`no tab ${name}`);
  return t;
}

async function openTab(w: Reader, name: string): Promise<void> {
  await tab(w, name).trigger("mousedown", { button: 0, ctrlKey: false });
  await flushPromises();
}

function frame(w: Reader): HTMLElement {
  return w.get('[data-testid="reader-frame"]').element as HTMLElement;
}

function mailWrapper(w: Reader): HTMLElement {
  const el = (w.get('[data-testid="reader-html"]').element as HTMLElement).shadowRoot?.querySelector<HTMLElement>(
    ".yerd-mail-body",
  );
  if (!el) throw new Error("no mail wrapper");
  return el;
}

function schemeOption(w: Reader, label: string) {
  const option = w.findAll('[data-testid="preview-scheme"] [role="radio"]').find((r) => r.text() === label);
  if (!option) throw new Error(`no scheme option ${label}`);
  return option;
}

async function pickScheme(w: Reader, label: string): Promise<void> {
  await schemeOption(w, label).trigger("click");
  await flushPromises();
}

function stubHostDark(): void {
  globalThis.matchMedia = vi.fn(() => ({
    matches: true,
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
  })) as unknown as typeof globalThis.matchMedia;
}

const originalMatchMedia = globalThis.matchMedia;
let storage = new Map<string, string>();

function button(text: string): HTMLButtonElement {
  const btn = Array.from(document.body.querySelectorAll("button")).find((b) => b.textContent?.trim() === text);
  if (!btn) throw new Error(`no button "${text}"`);
  return btn;
}

beforeEach(() => {
  storage = new Map<string, string>();
  vi.stubGlobal("localStorage", {
    getItem: (k: string) => storage.get(k) ?? null,
    setItem: (k: string, v: string) => void storage.set(k, v),
    removeItem: (k: string) => void storage.delete(k),
    clear: () => storage.clear(),
  });
  invokeMock.mockReset();
  openUrl.mockReset().mockResolvedValue(undefined);
  openPath.mockReset().mockResolvedValue(undefined);
  for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
});

afterEach(() => {
  mounted.forEach((w) => w.unmount());
  mounted.length = 0;
  document.body.innerHTML = "";
  globalThis.matchMedia = originalMatchMedia;
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  document.documentElement.classList.remove("dark");
});

describe("MailReader", () => {
  it("shows the header and renders HTML into the shadow root", async () => {
    const w = await mountReader();
    expect(w.get('[data-testid="reader-subject"]').text()).toBe("Reset Password Notification");
    expect(w.get('[data-testid="reader-meta"]').text()).toContain("<hello@codestash.test>");
    expect(w.get('[data-testid="reader-meta"]').text()).toContain("Today 14:32");
    expect(tab(w, "Preview").attributes("data-state")).toBe("active");
    expect(shadowHtml(w)).toContain('id="sentinel"');
  });

  it("opens a text-only mail on Text with Preview disabled", async () => {
    const w = await mountReader({ detail: TEXT_ONLY });
    expect(tab(w, "Text").attributes("data-state")).toBe("active");
    expect(tab(w, "Preview").attributes("disabled")).toBeDefined();
  });

  it("lists headers and the remote content", async () => {
    const w = await mountReader();
    await openTab(w, "Headers");
    const text = w.get('[data-testid="reader-headers"]').text();
    expect(text).toContain("Message-ID");
    expect(text).toContain("Symfony Mailer");
    expect(text).toContain("https://codestash.test/img/logo.png");
  });

  it("blocks remote images until Load and resets on a new message", async () => {
    const w = await mountReader();
    expect(w.get('[data-testid="remote-bar"]').text()).toContain("1 remote image blocked");
    expect(shadowHtml(w)).not.toContain("https://codestash.test/img/logo.png");
    await w.get('[data-testid="remote-bar"] button').trigger("click");
    await flushPromises();
    expect(shadowHtml(w)).toContain("https://codestash.test/img/logo.png");
    expect(w.get('[data-testid="remote-bar"]').text()).toContain("Remote content loaded");
    await openTab(w, "Headers");
    await w.setProps({ detail: detail({ id: "m3" }) });
    await flushPromises();
    expect(tab(w, "Preview").attributes("data-state")).toBe("active");
    expect(w.get('[data-testid="remote-bar"]').text()).toContain("1 remote image blocked");
    expect(shadowHtml(w)).not.toContain("https://codestash.test/img/logo.png");
  });

  it("opens a link clicked in the text body", async () => {
    const w = await mountReader({ detail: TEXT_ONLY });
    await w.get('[data-testid="reader-text"] a').trigger("click");
    await flushPromises();
    expect(openUrl).toHaveBeenCalledWith("https://codestash.test/reset");
  });

  it("saves and opens an attachment, and toasts a failure", async () => {
    invokeMock.mockResolvedValueOnce("/tmp/INV-1042.pdf").mockRejectedValueOnce(new Error("disk full"));
    const att = { filename: "INV-1042.pdf", content_type: "application/pdf", size: 49152, data: "AAA=" };
    const w = await mountReader({ detail: detail({ attachments: [att] }) });
    expect(w.get('[data-testid="reader-attachments"]').text()).toContain("1 attachment");
    expect(w.get('[data-testid="reader-attachments"]').text()).toContain("PDF · 48");
    const tile = w.get('[data-testid="reader-attachments"] button');
    await tile.trigger("click");
    await flushPromises();
    expect(invokeMock).toHaveBeenCalledWith("save_mail_attachment", { filename: "INV-1042.pdf", data: "AAA=" });
    expect(openPath).toHaveBeenCalledWith("/tmp/INV-1042.pdf");
    await tile.trigger("click");
    await flushPromises();
    expect(useToast().toasts.value.map((t) => t.title)).toContain("Couldn't open attachment");
  });

  it("confirms Delete for the message it was opened on", async () => {
    const w = await mountReader();
    await w.findAll("button").find((b) => b.text() === "Delete")?.trigger("click");
    await flushPromises();
    expect(document.body.textContent).toContain("“Reset Password Notification” will be deleted.");
    button("Cancel").click();
    await flushPromises();
    expect(w.emitted("delete")).toBeUndefined();
    await w.findAll("button").find((b) => b.text() === "Delete")?.trigger("click");
    await flushPromises();
    await w.setProps({ detail: detail({ id: "other" }) });
    const confirm = Array.from(document.body.querySelectorAll('[role="alertdialog"] button')).find(
      (b) => b.textContent?.trim() === "Delete",
    ) as HTMLButtonElement;
    confirm.click();
    await flushPromises();
    expect(w.emitted("delete")).toEqual([["m1"]]);
  });

  it("offers Delete for a message whose body could not be read", async () => {
    const w = await mountReader({ detail: null, failedId: "broken" });
    expect(w.get('[data-testid="reader-failed"]').text()).toContain("couldn't be opened");
    await w.get('[data-testid="reader-failed"] button').trigger("click");
    await flushPromises();
    expect(document.body.textContent).toContain("“(unreadable message)” will be deleted.");
    const confirm = Array.from(document.body.querySelectorAll('[role="alertdialog"] button')).find(
      (b) => b.textContent?.trim() === "Delete",
    ) as HTMLButtonElement;
    confirm.click();
    await flushPromises();
    expect(w.emitted("delete")).toEqual([["broken"]]);
  });

  it.each([
    ["a bare # link", '<a id="link" href="#">Unsubscribe</a>'],
    ["a #fragment link", '<p id="top">Top</p><a id="link" href="#top">Back to top</a>'],
    ["a missing #fragment", '<a id="link" href="#nowhere">Nowhere</a>'],
    ["a relative link", '<a id="link" href="/account">Account</a>'],
  ])("cancels %s so the app route never changes", async (_, html) => {
    window.location.hash = "#/mail";
    const w = await mountReader({ detail: detail({ html_body: html }) });
    const root = (w.get('[data-testid="reader-html"]').element as HTMLElement).shadowRoot;
    const link = root?.getElementById("link");
    if (!link) throw new Error("no link");
    const click = new MouseEvent("click", { bubbles: true, cancelable: true, composed: true });
    link.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    expect(window.location.hash).toBe("#/mail");
    expect(openUrl).not.toHaveBeenCalled();
  });

  it("scrolls the reader frame to a #fragment target", async () => {
    const w = await mountReader({ detail: detail({ html_body: '<a id="link" href="#end">Jump</a><p id="end">End</p>' }) });
    const frame = w.get('[data-testid="reader-frame"]').element as HTMLElement;
    const root = (w.get('[data-testid="reader-html"]').element as HTMLElement).shadowRoot;
    const target = root?.getElementById("end");
    if (!target) throw new Error("no target");
    vi.spyOn(frame, "getBoundingClientRect").mockReturnValue({ top: 100 } as DOMRect);
    vi.spyOn(target, "getBoundingClientRect").mockReturnValue({ top: 420 } as DOMRect);
    root?.getElementById("link")?.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, composed: true }));
    expect(frame.scrollTop).toBe(320);
  });

  it("contains the message so its CSS cannot cover the app", async () => {
    const w = await mountReader({
      detail: detail({
        html_body:
          '<html><head><style>:host { position: fixed !important; inset: 0 !important; }</style></head><body><div style="position:fixed;inset:0">x</div></body></html>',
      }),
    });
    const frame = w.get('[data-testid="reader-frame"]').element as HTMLElement;
    expect(frame.style.getPropertyValue("contain")).toBe("layout paint");
    expect(frame.style.isolation).toBe("isolate");
    expect(frame.style.transform).toBe("translateZ(0)");
    expect(frame.contains(w.get('[data-testid="reader-html"]').element)).toBe(true);
    expect(shadowHtml(w)).not.toMatch(/:host\s*\{\s*position/);
    expect(shadowHtml(w)).toContain(":not(*) { position: fixed !important;");
  });

  it("shows a close button when closable and disables Delete while deleting", async () => {
    const w = await mountReader({ closable: true, deleting: true });
    await w.get('[aria-label="Close message"]').trigger("click");
    expect(w.emitted("close")).toHaveLength(1);
    expect(w.findAll("button").find((b) => b.text() === "Delete")?.attributes("disabled")).toBeDefined();
  });

  it("shows the raw HTML source as text and disables the tab without an HTML part", async () => {
    const w = await mountReader({
      detail: detail({ html_body: '<p>Hi</p><script>x()</script><img src="https://codestash.test/img/logo.png">' }),
    });
    await openTab(w, "HTML");
    const source = w.get('[data-testid="reader-html-source"]');
    expect(source.text()).toContain("https://codestash.test/img/logo.png");
    expect(source.text()).toContain("<script>x()</script>");
    expect(source.element.children).toHaveLength(0);
    const textOnly = await mountReader({ detail: TEXT_ONLY });
    expect(tab(textOnly, "HTML").attributes("disabled")).toBeDefined();
  });

  it("shows the appearance control on Preview only, defaulting to Auto", async () => {
    const w = await mountReader();
    expect(schemeOption(w, "Auto").attributes("data-state")).toBe("checked");
    await openTab(w, "Text");
    expect(w.find('[data-testid="preview-scheme"]').exists()).toBe(false);
    await openTab(w, "HTML");
    expect(w.find('[data-testid="preview-scheme"]').exists()).toBe(false);
  });

  it("keeps the mail's media queries as authored in Auto and maps body onto the wrapper", async () => {
    const w = await mountReader({ detail: DARK_CSS });
    expect(shadowHtml(w)).toContain("prefers-color-scheme: dark");
    expect(shadowHtml(w)).toContain(".yerd-mail-body{background:#111}");
  });

  it("forces the mail dark without touching the app theme, and remembers it", async () => {
    const w = await mountReader({ detail: DARK_CSS });
    await pickScheme(w, "Dark");
    expect(shadowHtml(w)).toContain("prefers-color-scheme: light");
    expect(mailWrapper(w).dataset.scheme).toBe("dark");
    expect(frame(w).style.getPropertyValue("color-scheme")).toBe("dark");
    expect(storage.get("yerd.mail.previewScheme")).toBe("dark");
    expect(document.documentElement.classList.contains("dark")).toBe(false);
    await w.setProps({ detail: { ...DARK_CSS, id: "m9" } });
    await flushPromises();
    expect(schemeOption(w, "Dark").attributes("data-state")).toBe("checked");
    expect(mailWrapper(w).dataset.scheme).toBe("dark");
  });

  it("mounts with a stored Light mode", async () => {
    storage.set("yerd.mail.previewScheme", "light");
    const w = await mountReader({ detail: DARK_CSS });
    expect(schemeOption(w, "Light").attributes("data-state")).toBe("checked");
    expect(mailWrapper(w).dataset.scheme).toBe("light");
  });

  it.each([
    ["Light", "prefers-color-scheme: light"],
    ["Dark", "prefers-color-scheme: dark"],
  ])("on a dark host, %s renders %s", async (label, expected) => {
    stubHostDark();
    const w = await mountReader({ detail: DARK_CSS });
    await pickScheme(w, label);
    expect(shadowHtml(w)).toContain(expected);
  });

  it("carries the body classes onto the wrapper", async () => {
    const w = await mountReader({ detail: detail({ html_body: BILLET }) });
    expect(mailWrapper(w).classList.contains("yerd-mail-body")).toBe(true);
    expect(mailWrapper(w).classList.contains("bg-page")).toBe(true);
  });

  it("paints a dark canvas in Auto on a dark host for a mail with dark styles", async () => {
    stubHostDark();
    const w = await mountReader({ detail: DARK_CSS });
    expect(frame(w).style.backgroundColor).toBe("rgb(28, 28, 30)");
    expect(frame(w).style.getPropertyValue("color-scheme")).toBe("dark");
    expect(mailWrapper(w).dataset.canvas).toBe("dark");
  });

  it("keeps the white canvas in Auto on a dark host for a mail without dark styles", async () => {
    stubHostDark();
    const w = await mountReader();
    expect(frame(w).style.backgroundColor).toBe("");
    expect(mailWrapper(w).dataset.canvas).toBeUndefined();
  });

  it("paints the mail's own page background in Auto", async () => {
    const w = await mountReader({ detail: detail({ html_body: '<body bgcolor="#000"><p>Hi</p></body>' }) });
    expect(frame(w).style.backgroundColor).toBe("rgb(0, 0, 0)");
  });

  it("keeps a mail's light page background and text when forced Dark", async () => {
    const w = await mountReader({ detail: detail({ html_body: '<body bgcolor="#fff"><p>Hi</p></body>' }) });
    await pickScheme(w, "Dark");
    expect(frame(w).style.backgroundColor).toBe("rgb(255, 255, 255)");
    expect(mailWrapper(w).dataset.canvas).toBeUndefined();
  });

  it("renders a mail without dark styles unchanged when forced Dark", async () => {
    const w = await mountReader({ detail: detail({ html_body: '<p>Hi <a href="https://codestash.test">link</a></p>' }) });
    await pickScheme(w, "Dark");
    expect(frame(w).style.backgroundColor).toBe("");
    expect(mailWrapper(w).dataset.canvas).toBeUndefined();
    expect(mailWrapper(w).dataset.scheme).toBe("light");
    expect(frame(w).style.getPropertyValue("color-scheme")).toBe("light");
  });

  it.each(["Auto", "Light"])("pins a mail without dark styles to light in %s under a dark app theme", async (label) => {
    document.documentElement.classList.add("dark");
    const w = await mountReader({ detail: detail({ html_body: '<p>Hi <a href="https://codestash.test">link</a></p>' }) });
    await pickScheme(w, label);
    expect(mailWrapper(w).dataset.scheme).toBe("light");
    expect(frame(w).style.getPropertyValue("color-scheme")).toBe("light");
  });

  it("keeps dark default text off a light page the mail paints itself when forced Dark", async () => {
    const w = await mountReader({
      detail: detail({
        html_body:
          '<html><head><style>@media (prefers-color-scheme: dark){.logo-dark{display:block}}</style></head><body bgcolor="#ffffff"><p>Hello</p></body></html>',
      }),
    });
    await pickScheme(w, "Dark");
    expect(frame(w).style.backgroundColor).toBe("rgb(255, 255, 255)");
    expect(mailWrapper(w).dataset.canvas).toBeUndefined();
  });

  it.each([
    ["an unrecognised", "hwb(0 0% 95%)", "dark"],
    ["a dark oklch", "oklch(20% 0 0)", "dark"],
    ["a light oklch", "oklch(0.97 0 0)", undefined],
  ])("reads %s page colour when choosing the default text in forced Dark", async (_, painted, expected) => {
    const original = window.getComputedStyle.bind(window);
    vi.spyOn(window, "getComputedStyle").mockImplementation((el, pseudo) =>
      el instanceof HTMLElement && el.classList.contains("yerd-mail-body")
        ? ({ backgroundColor: painted } as CSSStyleDeclaration)
        : original(el, pseudo),
    );
    const w = await mountReader({
      detail: detail({ html_body: "<style>:root{color-scheme:light dark}</style><p>Hello</p>" }),
    });
    await pickScheme(w, "Dark");
    expect(mailWrapper(w).dataset.canvas).toBe(expected);
  });

  it("keeps dark default text off a page the mail paints with a gradient when forced Dark", async () => {
    const original = window.getComputedStyle.bind(window);
    vi.spyOn(window, "getComputedStyle").mockImplementation((el, pseudo) =>
      el instanceof HTMLElement && el.classList.contains("yerd-mail-body")
        ? ({ backgroundColor: "rgba(0, 0, 0, 0)", backgroundImage: "linear-gradient(white, white)" } as CSSStyleDeclaration)
        : original(el, pseudo),
    );
    const w = await mountReader({
      detail: detail({
        html_body:
          '<html><head><style>:root{color-scheme:light dark}</style></head><body style="background:linear-gradient(white,white)"><p>Hello</p></body></html>',
      }),
    });
    await pickScheme(w, "Dark");
    expect(mailWrapper(w).dataset.canvas).toBeUndefined();
    expect(frame(w).style.getPropertyValue("color-scheme")).toBe("dark");
  });

  it("keeps the wrapper's default text out of reach of plain type selectors", async () => {
    const w = await mountReader({ detail: detail({ html_body: "<style>div{color:#ffffff}</style><p>x</p>" }) });
    const css = shadowHtml(w);
    expect(css).toMatch(/\.yerd-mail-body \{[^}]*color: #111;/);
    expect(css).toContain('.yerd-mail-body:where([data-canvas="dark"]) { color: #e5e5e7; }');
    expect(css).toContain('.yerd-mail-body:where([data-scheme="dark"]) { color-scheme: dark; }');
    expect(css).toContain('.yerd-mail-body:where([data-scheme="light"]) { color-scheme: light; }');
    expect(css).not.toContain(":where(.yerd-mail-body");
    expect(css.indexOf("color: #e5e5e7")).toBeLessThan(css.indexOf("div{color:#ffffff}"));
  });

  it("keeps light default text over a dark page the mail paints itself when forced Dark", async () => {
    const w = await mountReader({
      detail: detail({
        html_body: '<html><head><style>:root{color-scheme:light dark}</style></head><body bgcolor="#121212"><p>Hello</p></body></html>',
      }),
    });
    await pickScheme(w, "Dark");
    expect(frame(w).style.backgroundColor).toBe("rgb(18, 18, 18)");
    expect(mailWrapper(w).dataset.canvas).toBe("dark");
  });

  it("gives a mail that paints its own dark page light default text when forced Dark", async () => {
    const w = await mountReader({
      detail: detail({
        html_body:
          "<style>:root{color-scheme:light dark}@media (prefers-color-scheme: dark){body{background:#121212}}</style><p>Hello</p>",
      }),
    });
    await pickScheme(w, "Dark");
    expect(mailWrapper(w).dataset.canvas).toBe("dark");
    expect(mailWrapper(w).dataset.scheme).toBe("dark");
    expect(shadowHtml(w)).toContain('.yerd-mail-body:where([data-canvas="dark"]) { color: #e5e5e7; }');
    expect(frame(w).style.getPropertyValue("color-scheme")).toBe("dark");
  });

  it("darkens the scrollbar in Auto on a dark host even over a mail's white page", async () => {
    stubHostDark();
    const w = await mountReader({
      detail: detail({
        html_body:
          '<html><head><style>@media (prefers-color-scheme: dark){p{color:#fff}}</style></head><body bgcolor="#fff"><p>Hi</p></body></html>',
      }),
    });
    expect(frame(w).style.backgroundColor).toBe("rgb(255, 255, 255)");
    expect(frame(w).style.getPropertyValue("color-scheme")).toBe("dark");
  });
});
