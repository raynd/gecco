import type { Meta, StoryObj } from "@storybook/react";
import breakpointsManifest from "@build/breakpoints/manifest/breakpoints.manifest.json";

interface BreakpointEntry {
  name: string;
  path: string;
  value: string;
  cssVar: string;
}

interface BreakpointsManifest {
  tokens: BreakpointEntry[];
  prefix: string;
}

const manifest = breakpointsManifest as unknown as BreakpointsManifest;

function BreakpointsTable() {
  const tokens: BreakpointEntry[] = manifest.tokens ?? [];

  return (
    <div style={{ fontFamily: "sans-serif", padding: "1rem" }}>
      <p style={{ color: "#6b7280", marginBottom: "1rem", fontSize: "0.875rem" }}>
        Breakpoint dimension values — sourced live from the Figma{" "}
        <strong>Breakpoints</strong> collection via the artx Figma adapter.
      </p>
      <table style={{ borderCollapse: "collapse", width: "100%", fontSize: "0.875rem" }}>
        <thead>
          <tr style={{ borderBottom: "2px solid #e5e7eb" }}>
            {["Name", "CSS variable", "Value"].map((h) => (
              <th
                key={h}
                style={{ textAlign: "left", padding: "0.5rem 0.75rem", color: "#374151", fontWeight: 600 }}
              >
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {tokens.map((t) => (
            <tr key={t.path} style={{ borderBottom: "1px solid #f3f4f6" }}>
              <td style={{ padding: "0.5rem 0.75rem", fontWeight: 500 }}>{t.name ?? t.path}</td>
              <td style={{ padding: "0.5rem 0.75rem", fontFamily: "monospace", color: "#7c3aed" }}>
                {t.cssVar ?? `--${manifest.prefix}-bp-${t.path}`}
              </td>
              <td style={{ padding: "0.5rem 0.75rem", fontFamily: "monospace" }}>{t.value}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

const meta = {
  title: "Foundation/Breakpoints",
  component: BreakpointsTable,
  parameters: {
    docs: {
      description: {
        component: `
Breakpoint dimension values sourced from Figma — the single source of truth
for the viewport thresholds used in responsive typography and spacing domains.

Run \`artx build breakpoints\` to regenerate from the Figma **Breakpoints** collection.
        `,
      },
    },
  },
} satisfies Meta<typeof BreakpointsTable>;

export default meta;
type Story = StoryObj<typeof meta>;

export const BreakpointScale: Story = {
  name: "Breakpoint Scale",
};
