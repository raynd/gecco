import type { HTMLAttributes } from 'react';
import { CardBase } from '@/components/Bare';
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
  const cls = [styles.ui, styles[variant], compact ? styles.compact : '', className]
    .filter(Boolean)
    .join(' ');

  return (
    <CardBase
      className={cls}
      header={header}
      footer={footer}
      headerClassName={styles.header}
      bodyClassName={styles.body}
      footerClassName={styles.footer}
      {...rest}
    >
      {children}
    </CardBase>
  );
}
