import { mount } from "@vue/test-utils";
import { Activity } from "lucide-vue-next";
import { describe, expect, it } from "vitest";

import EmptyState from "./EmptyState.vue";

describe("EmptyState", () => {
  it.each([
    [false, "border-dashed", "flex-1"],
    [true, "flex-1", "border-dashed"],
  ])("page=%s lays out as a panel or a centred page", (page, has, lacks) => {
    const w = mount(EmptyState, {
      props: { icon: Activity, title: "Nothing yet", description: "Do a thing.", page },
      slots: { default: "<button>Go</button>" },
    });
    expect(w.classes()).toContain(has);
    expect(w.classes()).not.toContain(lacks);
    expect(w.text()).toContain("Nothing yet");
    expect(w.text()).toContain("Do a thing.");
    expect(w.find("button").exists()).toBe(true);
  });
});
