import type { SVGProps } from "react";

type IconProps = SVGProps<SVGSVGElement> & { size?: number };

export function AppMark({ size = 16, ...props }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 18 18" fill="none" aria-hidden="true" {...props}>
      <rect x="1.25" y="1.25" width="15.5" height="15.5" rx="4.25" stroke="currentColor" strokeWidth="1.4" />
      <rect x="4.5" y="9.8" width="2.1" height="3.7" rx="1" fill="currentColor" opacity="0.55" />
      <rect x="7.95" y="7.2" width="2.1" height="6.3" rx="1" fill="currentColor" opacity="0.82" />
      <rect x="11.4" y="4.5" width="2.1" height="9" rx="1" fill="currentColor" />
    </svg>
  );
}

/** Minimal geometric monochrome knot representing ChatGPT */
export function ChatGptGlyph({ size = 15, ...props }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true" {...props}>
      <path
        d="M12 3.2c1.7 0 3.2 1 3.9 2.5a4.3 4.3 0 0 1 4.5 2.1 4.3 4.3 0 0 1-.5 4.9 4.3 4.3 0 0 1-.5 4.9 4.3 4.3 0 0 1-4.6 2 4.3 4.3 0 0 1-7.6 0 4.3 4.3 0 0 1-4.6-2 4.3 4.3 0 0 1-.5-4.9 4.3 4.3 0 0 1-.5-4.9 4.3 4.3 0 0 1 4.5-2.1A4.3 4.3 0 0 1 12 3.2Z"
        stroke="currentColor"
        strokeWidth="1.7"
        strokeLinejoin="round"
      />
      <polygon
        points="12,8.4 15.1,10.2 15.1,13.8 12,15.6 8.9,13.8 8.9,10.2"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/** Minimal monochrome 4-point star representing Gemini */
export function GeminiGlyph({ size = 15, ...props }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true" {...props}>
      <path
        d="M12 2.8C12.7 8.1 15.9 11.3 21.2 12C15.9 12.7 12.7 15.9 12 21.2C11.3 15.9 8.1 12.7 2.8 12C8.1 11.3 11.3 8.1 12 2.8Z"
        stroke="currentColor"
        strokeWidth="1.7"
        strokeLinejoin="round"
      />
    </svg>
  );
}

/** Minimal monochrome radial starburst representing Claude */
export function ClaudeGlyph({ size = 15, ...props }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true" {...props}>
      <path
        d="M12 3v18M3 12h18M5.6 5.6l12.8 12.8M18.4 5.6L5.6 18.4"
        stroke="currentColor"
        strokeWidth="1.75"
        strokeLinecap="round"
      />
      <circle cx="12" cy="12" r="2.2" fill="currentColor" />
    </svg>
  );
}

/** Minimal monochrome wave/terminal glyph representing DeepSeek API */
export function DeepSeekGlyph({ size = 15, ...props }: IconProps) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true" {...props}>
      <path
        d="M4 13.2c1.8-4.4 5-7.2 8.7-7.2 4.3 0 7.3 3 7.3 6.7 0 3.6-2.9 6.3-7.5 6.3-3.4 0-6.2-1.8-7.7-4.5"
        stroke="currentColor"
        strokeWidth="1.7"
        strokeLinecap="round"
      />
      <path
        d="M8.5 13.5c1-1.9 2.6-3 4.4-3 1.9 0 3.3 1.2 3.3 2.8s-1.4 2.7-3.4 2.7"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
      />
      <circle cx="12.7" cy="13.2" r="1.15" fill="currentColor" />
    </svg>
  );
}

export function ProviderGlyph({ id, size = 15 }: { id: string; size?: number }) {
  switch (id) {
    case "chatgpt":
      return <ChatGptGlyph size={size} />;
    case "gemini":
      return <GeminiGlyph size={size} />;
    case "claude":
      return <ClaudeGlyph size={size} />;
    case "deepseek":
      return <DeepSeekGlyph size={size} />;
    default:
      return <AppMark size={size} />;
  }
}
