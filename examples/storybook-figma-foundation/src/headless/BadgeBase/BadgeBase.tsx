import type { HTMLAttributes } from "react";
import styles from "./BadgeBase.module.css";

export interface BadgeBaseProps extends HTMLAttributes<HTMLSpanElement> {}

export function BadgeBase({
  className = "",
  children,
  ...rest
}: BadgeBaseProps) {
  const cls = [styles.root, className].filter(Boolean).join(" ");
  return (
    <span className={cls} {...rest}>
      {children}
    </span>
  );
}
