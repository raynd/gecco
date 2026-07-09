import type { ButtonHTMLAttributes } from 'react';
import styles from './Button.module.scss';

export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'destructive';
export type ButtonSize = 'sm' | 'md' | 'lg';

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
	variant?: ButtonVariant;
	size?: ButtonSize;
	/** Full-width block button */
	block?: boolean;
}

export function Button({
	variant = 'primary',
	size = 'md',
	block = false,
	className = '',
	children,
	...rest
}: ButtonProps) {
	const cls = [
		styles.button,
		styles[variant],
		styles[size],
		block ? styles.block : '',
		className,
	]
		.filter(Boolean)
		.join(' ');

	return (
		<button className={cls} {...rest}>
			{children}
		</button>
	);
}
