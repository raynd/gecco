import type { ButtonHTMLAttributes, ReactNode } from 'react';
import type { ButtonSize, ButtonVariant } from '../Button';
import { Button } from '../Button';
import styles from '../Button/Button.module.scss';
import type { IconName, IconSize } from '../SubComponents';
import { IconGlyph } from '../SubComponents';

export type IconPlacement = 'start' | 'end';

export interface ButtonWithIconProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
  block?: boolean;
  icon: IconName;
  iconSize?: IconSize;
  iconPlacement?: IconPlacement;
  children: ReactNode;
}

export function ButtonWithIcon({
  icon,
  iconSize,
  iconPlacement = 'end',
  size = 'md',
  children,
  ...rest
}: ButtonWithIconProps) {
  const resolvedIconSize = iconSize ?? size;
  const iconNode = <IconGlyph name={icon} size={resolvedIconSize} className={styles.iconSlot} />;

  return (
    <Button className={styles.withIcon} size={size} {...rest}>
      {iconPlacement === 'start' && iconNode}
      {children}
      {iconPlacement === 'end' && iconNode}
    </Button>
  );
}
