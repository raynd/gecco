import type { HTMLAttributes } from 'react';
import styles from './Badge.module.scss';

export type BadgeVariant =
	| 'default'
	| 'brand'
	| 'accent'
	| 'success'
	| 'error'
	| 'warning'
	| 'info';

export interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
	variant?: BadgeVariant;
	/** Dot indicator instead of text */
	dot?: boolean;
}

export function Badge({ variant = 'default', dot = false, className = '', children, ...rest }: BadgeProps) {
	const cls = [styles.badge, styles[variant], dot ? styles.dot : '', className]
		.filter(Boolean)
		.join(' ');

	return (
		<span className={cls} {...rest}>
			{!dot && children}
		</span>
	);
}
