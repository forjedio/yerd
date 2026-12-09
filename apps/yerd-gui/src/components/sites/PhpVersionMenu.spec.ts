import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { defineComponent, h, nextTick } from "vue";
import { afterEach, describe, expect, it, vi } from "vitest";

import PhpVersionMenu from "./PhpVersionMenu.vue";

const mounted: VueWrapper[] = [];

function mountMenu(onSelect = vi.fn(), onRowClick = vi.fn()) {
  const Host = defineComponent({
    setup() {
      return () =>
        h("div", { onClick: onRowClick }, [
          h(PhpVersionMenu, {
            site: "shop",
            php: "8.3",
            versions: ["8.4", "8.2", "8.3"],
            defaultPhp: "8.4",
            "data-testid": "pill",
            onSelect,
          }),
        ]);
    },
  });
  const w = mount(Host, { attachTo: document.body });
  mounted.push(w);
  return w;
}

async function settle(): Promise<void> {
  await flushPromises();
  await new Promise((resolve) => setTimeout(resolve, 0));
  await nextTick();
}

function trigger(): HTMLElement {
  const el = document.querySelector<HTMLElement>('[data-testid="pill"]');
  if (!el) throw new Error("no trigger");
  return el;
}

async function openMenu(): Promise<void> {
  trigger().dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
  await settle();
}

function items(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>('[role="menuitem"]'));
}

afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount());
  document.body.innerHTML = "";
});

describe("PhpVersionMenu", () => {
  it("shows the site's version on a labelled trigger that carries fallthrough attrs", () => {
    mountMenu();
    expect(trigger().textContent?.trim()).toBe("8.3");
    expect(trigger().getAttribute("aria-label")).toBe("PHP 8.3 for shop. Change PHP version");
  });

  it("lists the installed versions ascending and marks the default", async () => {
    mountMenu();
    await openMenu();
    expect(items().map((i) => i.dataset.php)).toEqual(["8.2", "8.3", "8.4"]);
    expect(items()[2]?.textContent).toContain("default");
    expect(items()[0]?.textContent).not.toContain("default");
  });

  it("emits select for a different version", async () => {
    const onSelect = vi.fn();
    mountMenu(onSelect);
    await openMenu();
    items()[2]?.click();
    await settle();
    expect(onSelect).toHaveBeenCalledWith("8.4");
  });

  it("does not emit when the current version is picked", async () => {
    const onSelect = vi.fn();
    mountMenu(onSelect);
    await openMenu();
    items()[1]?.click();
    await settle();
    expect(onSelect).not.toHaveBeenCalled();
  });

  it("does not let a trigger click reach the row", () => {
    const onRowClick = vi.fn();
    mountMenu(vi.fn(), onRowClick);
    trigger().click();
    expect(onRowClick).not.toHaveBeenCalled();
  });
});
