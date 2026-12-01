import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import InsightsActions from "./InsightsActions.vue";

function render(site: string | null = "acme", tracked = true, paused = false) {
  return mount(InsightsActions, { props: { site, tracked, range: "1h" as const, paused, busy: null } });
}

describe("InsightsActions", () => {
  it("offers only the three ranges", () => {
    expect(render().findAll('[role="radio"]').map((r) => r.text())).toEqual(["5m", "1h", "24h"]);
  });

  it("emits pause, clear and settings", async () => {
    const w = render();
    await w.get('[data-testid="pause"]').trigger("click");
    await w.get('[data-testid="clear"]').trigger("click");
    await w.get('[data-testid="settings"]').trigger("click");
    expect(w.emitted("togglePause")).toHaveLength(1);
    expect(w.emitted("clear")).toHaveLength(1);
    expect(w.emitted("settings")).toHaveLength(1);
  });

  it("pauses or resumes recording only for a site with a tab", () => {
    expect(render().get('[data-testid="pause"]').attributes("aria-label")).toBe("Pause recording");
    expect(render("acme", true, true).get('[data-testid="pause"]').attributes("aria-label")).toBe("Resume recording");
    expect(render("acme", false).get('[data-testid="pause"]').attributes("disabled")).toBeDefined();
    const busy = mount(InsightsActions, { props: { site: "acme", tracked: true, range: "1h" as const, paused: false, busy: "clear" as const } });
    expect(busy.get('[data-testid="pause"]').attributes("disabled")).toBeDefined();
  });

  it("can't clear without a site", () => {
    expect(render(null).get('[data-testid="clear"]').attributes("disabled")).toBeDefined();
  });
});
