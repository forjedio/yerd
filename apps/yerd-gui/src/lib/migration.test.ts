import { describe, expect, it } from "vitest";

import type { MigrationPreview } from "@/ipc/types";

import { asProjectConfig, declaredName, toolLabel, toolsLabel } from "./migration";

describe("migration helpers", () => {
  it("labels tools by their product names", () => {
    expect(toolLabel("envkit")).toBe("EnvKit");
    expect(toolLabel("valet")).toBe("Valet");
    expect(toolsLabel(["herd", "lerd"])).toBe("Herd, Lerd");
  });

  it("reads the declared name only from a name line", () => {
    expect(declaredName('php = "8.3"\nname = "shop"\n')).toBe("shop");
    expect(declaredName('php = "8.3"\n')).toBeNull();
    expect(declaredName(null)).toBeNull();
    expect(declaredName('php = "8.3"\n\n[[processes]]\nname = "vite"\ncommand = "npm run dev"\n')).toBeNull();
    expect(declaredName('name = "shop"\n\n[[processes]]\nname = "vite"\n')).toBe("shop");
  });

  it("turns a preview into a draft for the trust dialog", () => {
    const preview: MigrationPreview = {
      file: "/p/.yerd.toml",
      project_file_exists: false,
      site: "acme",
      detected: ["herd"],
      tool: "herd",
      contents: 'name = "shop"\n',
      unmapped: [],
      processes: [],
      processes_digest: null,
      processes_trusted: false,
    };
    expect(asProjectConfig(preview)).toMatchObject({
      file: "/p/.yerd.toml",
      exists: false,
      name: "shop",
      contents: 'name = "shop"\n',
    });
  });
});
