import type { HTMLAttributes } from 'react';
import styles from './Card.module.scss';

export type CardVariant = 'default' | 'elevated' | 'outlined' | 'tinted';

export interface CardProps extends HTMLAttributes<HTMLDivElement> {
	variant?: CardVariant;
	/** Optional header content */
	header?: React.ReactNode;
	/** Optional footer content */
	footer?: React.ReactNode;
	/** Compact padding */
	compact?: boolean;
}

export function Card({
	variant = 'default',
	header,
	footer,
	compact = false,
	className = '',
	children,
	...rest
}: CardProps) {
	const cls = [styles.card, styles[variant], compact ? styles.compact : '', className]
		.filter(Boolean)
		.join(' ');

	return (
		<div className={cls} {...rest}>
			{header && <div className={styles.header}>{header}</div>}
			<div className={styles.body}>{children}</div>
			{footer && <div className={styles.footer}>{footer}</div>}
		</div>
	);
}
