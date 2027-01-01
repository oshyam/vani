import type { ButtonHTMLAttributes, ReactNode } from "react";

type Props = ButtonHTMLAttributes<HTMLButtonElement> & {
  children: ReactNode;
  tone?: "primary" | "ghost" | "danger";
};

export function Button({ children, tone = "primary", className = "", ...props }: Props) {
  return (
    <button className={`btn btn-${tone} ${className}`.trim()} {...props}>
      {children}
    </button>
  );
}
