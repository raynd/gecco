/**
 * Augmented Fourth modular scale preset.
 * Mathematically: √2 ≈ 1.414
 *
 * @example
 * import { scale, ratio, name } from '@gecco/typography-scale-augmented-fourth';
 * console.log(ratio); // 1.414
 */

export const name = 'augmented-fourth';
// biome-ignore lint/suspicious/noApproximativeNumericConstant: Intentional design value
export const ratio = 1.414;
export const description = 'Square root of 2 — mathematically elegant';

export const scale = {
  name,
  ratio,
  description,
};

export default scale;
