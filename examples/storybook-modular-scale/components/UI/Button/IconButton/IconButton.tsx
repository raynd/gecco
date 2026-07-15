import type { ButtonHTMLAttributes } from 'react';
import { Button } from '../Button';
import type { ButtonSize, ButtonVariant } from '../Button';
import { IconGlyph } from '../SubComponents';
import type { IconName, IconSize } from '../SubComponents';
import styles from '../Button/Button.module.scss';

export interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
	variant?: ButtonVariant;
	size?: ButtonSize;
	block?: boolean;
	icon: IconName;
	iconSize?: IconSize;
	'aria-label': string;
}

export function IconButton({ icon, iconSize, size = 'md', className = '', ...rest }: IconButtonProps) {
	const cls = [styles.iconButton, className].filter(Boolean).join(' ');
	const resolvedIconSize = iconSize ?? size;

	return (
		<Button className={cls} size={size} {...rest}>
			<IconGlyph name={icon} size={resolvedIconSize} className={styles.iconSlot} />
		</Button>
	);
}
