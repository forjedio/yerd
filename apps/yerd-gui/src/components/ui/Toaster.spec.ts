import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, describe, expect, it, vi } from "vitest";

import { useToast } from "@/composables/useToast";

import Toaster from "./Toaster.vue";

let wrapper: VueWrapper | null = null;

function toasterButtons(): HTMLButtonElement[] {
  return Array.from(document.body.querySelectorAll<HTMLButtonElement>("[data-yerd-toaster] button"));
}

afterEach(() => {
  wrapper?.unmount();
  wrapper = null;
  const { toasts, dismiss } = useToast();
  for (const t of [...toasts.value]) dismiss(t.id);
  document.body.innerHTML = "";
});

describe("Toaster", () => {
  it("renders a toast's action and runs it once, then dismisses the toast", async () => {
    wrapper = mount(Toaster, { attachTo: document.body });
    const run = vi.fn();
    useToast().success("Update available", "Version 2.1.0", undefined, { label: "View update", run });
    await flushPromises();

    const action = toasterButtons().find((b) => b.textContent?.trim() === "View update");
    expect(action).toBeDefined();
    action?.click();
    await flushPromises();

    expect(run).toHaveBeenCalledOnce();
    expect(useToast().toasts.value).toHaveLength(0);
    expect(document.body.textContent).not.toContain("Update available");
  });

  it("renders only the dismiss button when a toast has no action", async () => {
    wrapper = mount(Toaster, { attachTo: document.body });
    useToast().info("Heads up");
    await flushPromises();

    const buttons = toasterButtons();
    expect(buttons).toHaveLength(1);
    expect(buttons[0]?.getAttribute("aria-label")).toBe("Dismiss");
  });
});
