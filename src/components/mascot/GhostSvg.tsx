import { useId } from "react";
import type { MascotState } from "./mascotEngine";

interface GhostSvgProps {
  state: MascotState;
  blinking: boolean;
  facing: -1 | 1;
  lookX: number; // -1..1
  lookY: number; // -1..1
  sizePx: number;
  theme: "light" | "dark";
  peekSide?: -1 | 1;
}

/**
 * Original minimalist monochrome white ghost character.
 * Shared across both Window Mode and Free Desktop Pet Mode.
 */
export function GhostSvg({
  state,
  blinking,
  facing,
  lookX,
  lookY,
  sizePx,
  theme,
  peekSide = 1,
}: GhostSvgProps) {
  const uid = useId().replace(/:/g, "");
  const gradId = `ghost-body-${uid}`;
  const shadowId = `ghost-shadow-${uid}`;

  // Smooth face tracking offset (clamped inside face area)
  const fx = Math.max(-3.2, Math.min(3.2, lookX * 3.0));
  const fy = Math.max(-2.0, Math.min(2.2, lookY * 2.0));

  const isLight = theme === "light";
  const isSleep = state === "sleep";
  const isHappy = state === "bounce";
  const isSurprised = state === "surprised" || state === "dragging";
  const isCurious = state === "curious";
  const isConfused = state === "confused";
  const isWake = state === "wake_up";
  const isPeek = state === "peek";

  const leanClass =
    state === "move"
      ? facing > 0
        ? "ghost-lean-right"
        : "ghost-lean-left"
      : isCurious
        ? facing > 0
          ? "ghost-tilt-right"
          : "ghost-tilt-left"
        : isPeek
          ? peekSide > 0
            ? "ghost-peek-right"
            : "ghost-peek-left"
          : "";

  const heightPx = Math.round(sizePx * (72 / 64));

  return (
    <div
      className={`ghost-stage ghost-state--${state} ${leanClass} ${isLight ? "ghost-theme--light" : "ghost-theme--dark"}`}
      style={{ width: sizePx, height: heightPx }}
      aria-hidden="true"
    >
      <svg
        className="ghost-svg"
        width={sizePx}
        height={heightPx}
        viewBox="0 0 64 72"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
      >
        <defs>
          <linearGradient id={gradId} x1="20" y1="10" x2="46" y2="58" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stopColor={isLight ? "#FFFFFF" : "#FAFAFC"} />
            <stop offset="68%" stopColor={isLight ? "#F6F6F8" : "#F0F0F4"} />
            <stop offset="100%" stopColor={isLight ? "#E6E6EB" : "#DCDCE3"} />
          </linearGradient>
          <radialGradient id={shadowId} cx="50%" cy="50%" r="50%">
            <stop offset="0%" stopColor={isLight ? "rgba(0,0,0,0.22)" : "rgba(0,0,0,0.52)"} />
            <stop offset="100%" stopColor="rgba(0,0,0,0)" />
          </radialGradient>
        </defs>

        {/* Grounding soft monochrome shadow */}
        <ellipse
          className="ghost-ground-shadow"
          cx="32"
          cy="64.5"
          rx="14.5"
          ry="3.6"
          fill={`url(#${shadowId})`}
        />

        {/* Subtle sleep Zzz or confused ? micro-indicators */}
        {isSleep && (
          <g className="ghost-zzz" fill={isLight ? "#525258" : "#C8C8D0"}>
            <text className="ghost-z1" x="45" y="17" fontSize="8" fontWeight="600" fontFamily="Inter, sans-serif">
              z
            </text>
            <text className="ghost-z2" x="51" y="10" fontSize="6.5" fontWeight="600" fontFamily="Inter, sans-serif">
              z
            </text>
          </g>
        )}

        {isConfused && (
          <text
            className="ghost-question"
            x="45"
            y="14"
            fontSize="10"
            fontWeight="600"
            fontFamily="Inter, sans-serif"
            fill={isLight ? "#3F3F46" : "#E4E4EA"}
          >
            ?
          </text>
        )}

        {/* Main animated ghost body group */}
        <g className="ghost-body-group">
          <g className="ghost-deform-group">
            {/* Soft organic rounded teardrop silhouette with gentle irregular hem */}
            <path
              className="ghost-silhouette"
              d="M 14.5 35.5 C 14.2 18.2, 22.2 11.2, 32 11.2 C 41.8 11.2, 49.8 18.2, 49.5 35.5 C 49.3 44.2, 51.0 50.0, 48.0 53.8 C 45.5 56.8, 42.3 52.3, 39.2 54.0 C 36.2 55.6, 34.6 58.0, 31.8 57.5 C 29.0 57.0, 27.6 53.6, 24.4 54.1 C 21.4 54.5, 18.8 57.0, 16.3 54.2 C 13.6 51.2, 14.7 44.6, 14.5 35.5 Z"
              fill={`url(#${gradId})`}
              stroke={isLight ? "rgba(18, 18, 22, 0.24)" : "rgba(255, 255, 255, 0.35)"}
              strokeWidth={isLight ? "1.35" : "0.8"}
              strokeLinejoin="round"
            />

            {/* Subtle soft inner top highlight for tactile pillowness */}
            <path
              d="M 22.5 18.5 C 25.5 15.2, 30.2 14.2, 34.5 14.8"
              stroke="#FFFFFF"
              strokeWidth="2.1"
              strokeLinecap="round"
              opacity={isLight ? "0.85" : "0.75"}
            />

            {/* Expressive face group tracking look direction */}
            <g
              className="ghost-face"
              style={{
                transform: `translate(${fx.toFixed(2)}px, ${fy.toFixed(2)}px)`,
              }}
            >
              {isSleep ? (
                <>
                  {/* Peaceful closed eyelids */}
                  <path
                    d="M 22.8 32.8 Q 25.6 35.0 28.4 32.8"
                    stroke="#141418"
                    strokeWidth="2"
                    strokeLinecap="round"
                    fill="none"
                  />
                  <path
                    d="M 35.6 32.8 Q 38.4 35.0 41.2 32.8"
                    stroke="#141418"
                    strokeWidth="2"
                    strokeLinecap="round"
                    fill="none"
                  />
                  <circle cx="32" cy="38.2" r="1.05" fill="#141418" opacity="0.55" />
                </>
              ) : isHappy ? (
                <>
                  {/* Joyful smiling arc eyes */}
                  <path
                    d="M 22.8 33.0 Q 25.6 29.8 28.4 33.0"
                    stroke="#141418"
                    strokeWidth="2.15"
                    strokeLinecap="round"
                    fill="none"
                  />
                  <path
                    d="M 35.6 33.0 Q 38.4 29.8 41.2 33.0"
                    stroke="#141418"
                    strokeWidth="2.15"
                    strokeLinecap="round"
                    fill="none"
                  />
                  <path
                    d="M 29.8 37.6 Q 32 39.8 34.2 37.6"
                    stroke="#141418"
                    strokeWidth="1.65"
                    strokeLinecap="round"
                    fill="none"
                  />
                </>
              ) : isWake ? (
                <>
                  {/* Gradual sleepy waking eyes */}
                  <rect x="22.8" y="31.5" width="5.4" height="2.4" rx="1.2" fill="#141418" />
                  <rect x="35.8" y="31.5" width="5.4" height="2.4" rx="1.2" fill="#141418" />
                  <ellipse cx="32" cy="38.2" rx="1.4" ry="1.6" fill="#141418" opacity="0.65" />
                </>
              ) : (
                <>
                  {/* Expressive obsidian eyes with natural blink & subtle catchlight */}
                  <g className={`ghost-eyes ${blinking ? "is-blinking" : ""}`}>
                    <ellipse
                      cx="25.6"
                      cy="31.8"
                      rx={isSurprised ? 2.9 : 2.5}
                      ry={isSurprised ? 3.8 : isConfused ? 2.7 : 3.4}
                      fill="#121216"
                    />
                    <ellipse
                      cx="38.4"
                      cy="31.8"
                      rx={isSurprised ? 2.9 : 2.5}
                      ry={isSurprised ? 3.8 : isCurious ? 3.9 : isConfused ? 3.7 : 3.4}
                      fill="#121216"
                    />
                    {!blinking && (
                      <>
                        <circle cx="24.7" cy="30.4" r="0.92" fill="#FFFFFF" opacity="0.9" />
                        <circle cx="37.5" cy="30.4" r="0.92" fill="#FFFFFF" opacity="0.9" />
                      </>
                    )}
                  </g>

                  {/* Discreet expressive micro-mouth */}
                  {isSurprised ? (
                    <ellipse cx="32" cy="38.5" rx="1.75" ry="2.2" fill="#141418" />
                  ) : isConfused ? (
                    <path
                      d="M 29.8 38.4 Q 31.2 37.3 32.3 38.4 Q 33.4 39.4 34.6 38.2"
                      stroke="#141418"
                      strokeWidth="1.5"
                      strokeLinecap="round"
                      fill="none"
                    />
                  ) : isCurious ? (
                    <circle cx="32.4" cy="38.1" r="1.15" fill="#141418" opacity="0.82" />
                  ) : (
                    <path
                      d="M 30.2 37.9 Q 32 39.2 33.8 37.9"
                      stroke="#141418"
                      strokeWidth="1.45"
                      strokeLinecap="round"
                      fill="none"
                      opacity="0.72"
                    />
                  )}
                </>
              )}
            </g>
          </g>
        </g>
      </svg>
    </div>
  );
}
