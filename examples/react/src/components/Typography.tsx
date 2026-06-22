import React, { ReactNode } from 'react';

interface HeadingProps {
  level?: 1 | 2 | 3 | 4 | 5 | 6;
  children: ReactNode;
  className?: string;
}

export function Heading({ level = 1, children, className = '' }: HeadingProps) {
  const Tag = (`h${level}` as any) as React.ElementType;
  const levelClass = level === 1 ? 'heading-2' : level === 2 ? 'heading-3' : `heading-${level}`;
  return (
    <Tag className={`ds-heading ds-${levelClass} ${className}`}>
      {children}
    </Tag>
  );
}

interface BodyProps {
  children: ReactNode;
  variant?: 'default' | 'subtle';
  className?: string;
}

export function Body({ children, variant = 'default', className = '' }: BodyProps) {
  return (
    <p className={`ds-body ds-body-${variant} ${className}`}>
      {children}
    </p>
  );
}

interface CaptionProps {
  children: ReactNode;
  className?: string;
}

export function Caption({ children, className = '' }: CaptionProps) {
  return (
    <small className={`ds-caption ${className}`}>
      {children}
    </small>
  );
}
