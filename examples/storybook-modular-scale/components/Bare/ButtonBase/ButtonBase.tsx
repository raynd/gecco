import type { ButtonHTMLAttributes } from 'react';
import styles from './ButtonBase.module.scss';

export interface ButtonBaseProps extends ButtonHTMLAttributes<HTMLButtonElement> {}

export function ButtonBase({ className = '', children, ...rest }: ButtonBaseProps) {
  const cls = [styles.root, className].filter(Boolean).join(' ');
  return (
    <button className={cls} {...rest}>
      {children}
    </button>
  );
}
