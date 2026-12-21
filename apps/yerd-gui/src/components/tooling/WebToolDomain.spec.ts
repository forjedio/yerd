import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const client = vi.hoisted(() => ({
  setWebToolDomain: vi.fn(),
  openInBrowser: vi.fn(),
}));

const daemon = vi.hoisted(() => ({ resolverInstalled: true }));

vi.mock("@/composables/useDaemon", async () => {
  const { ref } = await import("vue");
  const report = () =>
    ref({
      tld: "test",
      resolver_installed: daemon.resolverInstalled,
      http: { requested: 80, bound: 80, fell_back: false },
      https: { requested: 443, bound: 443, fell_back: false },
    });
  return { useDaemon: () => ({ report: report() }) };
});

vi.mock("@/ipc/client", () => ({ IpcError: class IpcError extends Error {}, ...client }));

import WebToolDomain from "./WebToolDomain.vue";
import { useToast } from "@/composables/useToast";
import type { ToolStatus } from "@/ipc/types";

const mounted: VueWrapper[] = [];

function adminer(conflict: string | null = null): ToolStatus {
  return {
    id: "adminer",
    display_name: "Adminer",
    installed: true,
    version: "v6.3.2",
    binaries: [],
    web_tool: { domain: "adminer.test", conflict },
  };
}

async function mountDomain(tool: ToolStatus = adminer(), locked = false) {
  const w = mount(WebToolDomain, { attachTo: document.body, props: { tool, locked } });
  mounted.push(w);
  await flushPromises();
  return w;
}

type Domain = Awaited<ReturnType<typeof mountDomain>>;

function button(w: Domain, text: string) {
  const btn = w.findAll("button").find((b) => b.text().trim() === text);
  if (!btn) throw new Error(`no button "${text}"`);
  return btn;
}

async function changeTo(w: Domain, domain: string) {
  await button(w, "Change").trigger("click");
  await flushPromises();
  await w.get('[aria-label="Adminer domain"]').setValue(domain);
  await button(w, "Save").trigger("click");
  await flushPromises();
}

function toasts() {
  return useToast().toasts.value.map((t) => [t.title, t.detail]);
}

beforeEach(() => {
  client.setWebToolDomain.mockReset().mockResolvedValue(undefined);
  client.openInBrowser.mockReset().mockResolvedValue(undefined);
  daemon.resolverInstalled = true;
  for (const t of [...useToast().toasts.value]) useToast().dismiss(t.id);
});

afterEach(() => {
  mounted.forEach((w) => w.unmount());
  mounted.length = 0;
  document.body.innerHTML = "";
});

describe("WebToolDomain", () => {
  it("shows the domain and no warning when nothing claims it", async () => {
    const w = await mountDomain();
    expect(w.get('[data-testid="web-tool-fqdn"]').text()).toBe("adminer.test");
    expect(w.find('[data-testid="web-tool-conflict"]').exists()).toBe(false);
  });

  it("opens the domain over http when clicked", async () => {
    const w = await mountDomain();
    await w.get('[data-testid="web-tool-fqdn"]').trigger("click");
    expect(client.openInBrowser).toHaveBeenCalledWith("http://adminer.test");
  });

  it("shows the domain as plain text while .test names don't resolve", async () => {
    daemon.resolverInstalled = false;
    const w = await mountDomain();
    const fqdn = w.get('[data-testid="web-tool-fqdn"]');
    expect(fqdn.element.tagName).toBe("SPAN");
    expect(fqdn.text()).toBe("adminer.test");
    expect(fqdn.find("svg").exists()).toBe(false);
    await fqdn.trigger("click");
    expect(client.openInBrowser).not.toHaveBeenCalled();
    expect(button(w, "Change").exists()).toBe(true);
  });

    it("swaps in the input when Change is clicked", async () => {
    const w = await mountDomain();
    await button(w, "Change").trigger("click");
    await flushPromises();
    expect(w.find('[aria-label="Adminer domain"]').exists()).toBe(true);
    expect(w.find('[data-testid="web-tool-fqdn"]').exists()).toBe(false);
  });

  it("warns when a site claims the domain", async () => {
    const w = await mountDomain(adminer("adminer"));
    expect(w.get('[data-testid="web-tool-conflict"]').text()).toBe(
      "adminer.test is used by adminer, so it opens that instead. Choose another domain.",
    );
  });

  it("prefills the input and saves the new domain", async () => {
    const w = await mountDomain();
    await button(w, "Change").trigger("click");
    await flushPromises();
    expect((w.get('[aria-label="Adminer domain"]').element as HTMLInputElement).value).toBe("adminer.test");
    await w.get('[aria-label="Adminer domain"]').setValue(" db.test ");
    await button(w, "Save").trigger("click");
    await flushPromises();
    expect(client.setWebToolDomain).toHaveBeenCalledWith("adminer", "db.test");
    expect(w.emitted("changed")).toHaveLength(1);
    expect(w.find('[aria-label="Adminer domain"]').exists()).toBe(false);
  });

  it("toasts a refusal and keeps the input open", async () => {
    client.setWebToolDomain.mockRejectedValue(new Error("shop.test is already used by shop."));
    const w = await mountDomain();
    await changeTo(w, "shop.test");
    expect(toasts()).toEqual([["Couldn't change the domain", "shop.test is already used by shop."]]);
    expect(w.emitted("changed")).toBeUndefined();
    expect((w.get('[aria-label="Adminer domain"]').element as HTMLInputElement).value).toBe("shop.test");
  });

  it("cancels without saving", async () => {
    const w = await mountDomain();
    await button(w, "Change").trigger("click");
    await flushPromises();
    await button(w, "Cancel").trigger("click");
    expect(w.find('[aria-label="Adminer domain"]').exists()).toBe(false);
    expect(client.setWebToolDomain).not.toHaveBeenCalled();
  });

  it("ignores Enter while the view locks with the editor open", async () => {
    const w = await mountDomain();
    await button(w, "Change").trigger("click");
    await flushPromises();
    await w.get('[aria-label="Adminer domain"]').setValue("db.test");
    await w.setProps({ locked: true });
    await w.get('[aria-label="Adminer domain"]').trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(client.setWebToolDomain).not.toHaveBeenCalled();
    expect((w.get('[aria-label="Adminer domain"]').element as HTMLInputElement).value).toBe("db.test");
    expect(button(w, "Save").attributes("disabled")).toBeDefined();
  });

  it("disables Change while the view is locked", async () => {
    const w = await mountDomain(adminer(), true);
    expect(button(w, "Change").attributes("disabled")).toBeDefined();
  });
});
