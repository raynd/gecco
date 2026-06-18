# @nova/foundation-breakpoints

Responsive breakpoint tokens for the design system.

## Breakpoints

| Token | Min-width | Description |
|-------|-----------|-------------|
| `vps` | 576px | Mobile — phone landscape |
| `vpm` | 768px | Tablet — portrait |
| `vpl` | 992px | Laptop — small desktops |
| `vpxl` | 1200px | Desktop — standard monitors |
| `vpxxl` | 1920px | Large desktop — Full HD and above |

## Usage

Breakpoints are consumed by the typography generator. They can also be used directly:

```css
@media (min-width: 992px) {
  /* Laptop and above */
}
```

## Format

DTCG-compliant (W3C Design Tokens Community Group).
