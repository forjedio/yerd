import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { MigrationPreview as Preview } from "@/ipc/types";

import MigrationPreview from "./MigrationPreview.vue";

function preview(overrides: Partial<Preview> = {}): Preview {
  return {
    file: "/p/acme/.yerd.toml",
    project_file_exists: false,
    site: null,
    detected: ["herd"],
    tool: "herd",
    contents: 'php = "8.3"\n',
    unmapped: [],
    processes: [],
    processes_digest: null,
    processes_trusted: false,
    ...overrides,
  };
}

describe("MigrationPreview", () => {
  it("shows one tool's file without a picker or an empty notes list", () => {
    const w = mount(MigrationPreview, { props: { preview: preview() } });
    expect(w.get('[data-testid="migration-contents"]').text()).toContain('php = "8.3"');
    expect(w.find('[data-testid="migration-tool-picker"]').exists()).toBe(false);
    expect(w.find('[data-testid="migration-unmapped"]').exists()).toBe(false);
  });

  it("emits pick when another of two tools is chosen", async () => {
    const w = mount(MigrationPreview, {
      props: { preview: preview({ detected: ["herd", "lerd"], tool: null, contents: null }) },
    });
    expect(w.find('[data-testid="migration-contents"]').exists()).toBe(false);
    const lerd = w.findAll('[role="radio"]').find((b) => b.text() === "Lerd");
    await lerd?.trigger("click");
    expect(w.emitted("pick")?.[0]).toEqual(["lerd"]);
  });

  it("lists the settings that are not imported with their reasons", () => {
    const w = mount(MigrationPreview, {
      props: {
        preview: preview({
          unmapped: [{ setting: "integrations", value: "forge", reason: "no key in .yerd.toml" }],
        }),
      },
    });
    const notes = w.get('[data-testid="migration-unmapped"]').text();
    expect(notes).toContain("integrations");
    expect(notes).toContain("forge");
    expect(notes).toContain("no key in .yerd.toml");
  });
});
