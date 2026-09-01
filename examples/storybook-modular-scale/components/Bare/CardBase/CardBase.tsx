import type { HTMLAttributes, ReactNode } from 'react';
import styles from './CardBase.module.scss';

export interface CardBaseProps extends HTMLAttributes<HTMLDivElement> {
  header?: ReactNode;
  footer?: ReactNode;
  headerClassName?: string;
  bodyClassName?: string;
  footerClassName?: string;
}

export function CardBase({
  header,
  footer,
  headerClassName = '',
  bodyClassName = '',
  footerClassName = '',
  className = '',
  children,
  ...rest
}: CardBaseProps) {
  const rootCls = [styles.root, className].filter(Boolean).join(' ');
  const headerCls = [styles.header, headerClassName].filter(Boolean).join(' ');
  const bodyCls = [styles.body, bodyClassName].filter(Boolean).join(' ');
  const footerCls = [styles.footer, footerClassName].filter(Boolean).join(' ');

  return (
    <div className={rootCls} {...rest}>
      {header && <div className={headerCls}>{header}</div>}
      <div className={bodyCls}>{children}</div>
      {footer && <div className={footerCls}>{footer}</div>}
    </div>
  );
}
