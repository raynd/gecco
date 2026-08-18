import type { HTMLAttributes } from "react";
import { BadgeBase } from "@headless/BadgeBase";
import styles from "./Badge.module.css";

export type BadgeVariant =
  "default" | "brand" | "accent" | "success" | "error" | "warning" | "info";

export interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  variant?: BadgeVariant;
  /** Dot indicator instead of text */
  dot?: boolean;
}

export function Badge({
  variant = "default",
  dot = false,
  className = "",
  children,
  ...rest
}: BadgeProps) {
  const cls = [styles.ui, styles[variant], dot ? styles.dot : "", className]
    .filter(Boolean)
    .join(" ");

  return (
    <BadgeBase className={cls} {...rest}>
      {!dot && children}
    </BadgeBase>
  );
}
