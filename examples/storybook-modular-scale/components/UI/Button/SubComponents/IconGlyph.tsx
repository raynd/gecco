import styles from './IconGlyph.module.scss';

export type IconName = 'arrow-right' | 'plus' | 'close' | 'chevron-down';
export type IconSize = 'sm' | 'md' | 'lg';

export interface IconGlyphProps {
  name: IconName;
  size?: IconSize;
  className?: string;
}

export function IconGlyph({ name, size = 'md', className = '' }: IconGlyphProps) {
  const cls = [styles.icon, styles[size], className].filter(Boolean).join(' ');

  switch (name) {
    case 'plus':
      return (
        <svg className={cls} viewBox="0 0 24 24" aria-hidden="true" focusable="false">
          <path d="M11 5h2v14h-2zM5 11h14v2H5z" />
        </svg>
      );
    case 'close':
      return (
        <svg className={cls} viewBox="0 0 24 24" aria-hidden="true" focusable="false">
          <path d="M6.7 5.3 12 10.6l5.3-5.3 1.4 1.4-5.3 5.3 5.3 5.3-1.4 1.4L12 13.4l-5.3 5.3-1.4-1.4 5.3-5.3-5.3-5.3z" />
        </svg>
      );
    case 'chevron-down':
      return (
        <svg className={cls} viewBox="0 0 24 24" aria-hidden="true" focusable="false">
          <path d="m12 15.5-6.5-6.5 1.4-1.4L12 12.7l5.1-5.1 1.4 1.4z" />
        </svg>
      );
    default:
      return (
        <svg className={cls} viewBox="0 0 24 24" aria-hidden="true" focusable="false">
          <path d="M13.2 5.3 12 6.5l4.4 4.4H5v1.8h11.4L12 17.1l1.2 1.2 6.5-6.5z" />
        </svg>
      );
  }
}
