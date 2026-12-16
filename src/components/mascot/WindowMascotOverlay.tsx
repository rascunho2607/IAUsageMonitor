import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import type { MascotSettings } from "../../types";
import { GhostSvg } from "./GhostSvg";
import {
  decideNextAutonomousState,
  easeInOutSine,
  mascotSizePx,
  mascotSpeedFactor,
  pickClickReaction,
  randBetween,
  reactionForAppEvent,
  type MascotAppEvent,
  type MascotState,
  type MascotWaypoint,
} from "./mascotEngine";

interface WindowMascotOverlayProps {
  settings: MascotSettings;
  theme: "light" | "dark";
  compact: boolean;
}

function collectWindowWaypoints(
  shell: HTMLElement,
  ghostW: number,
  ghostH: number,
): MascotWaypoint[] {
  const sr = shell.getBoundingClientRect();
  if (sr.width < 120 || sr.height < 100) return [];

  const points: MascotWaypoint[] = [];
  const footerH = 30;
  const headerH = 40;
  const maxX = Math.max(8, sr.width - ghostW - 8);
  const maxY = Math.max(headerH, sr.height - footerH - ghostH - 2);

  // Quiet bottom corners right above the footer
  points.push({ x: maxX - 2, y: maxY, kind: "corner" });
  points.push({ x: 8, y: maxY, kind: "corner" });

  // Shy peek spots at the left/right edges of the window
  const midY = Math.max(headerH + 10, Math.min(maxY - 10, sr.height * 0.45));
  points.push({ x: -Math.round(ghostW * 0.28), y: midY, kind: "peek_left" });
  points.push({ x: sr.width - Math.round(ghostW * 0.72), y: midY, kind: "peek_right" });

  // Card ledges and quiet upper-edge perches (avoiding numbers & header buttons)
  const cards = shell.querySelectorAll<HTMLElement>(
    ".provider-row, .deepseek-card, .compact-row, .compact-deepseek",
  );
  cards.forEach((card) => {
    const cr = card.getBoundingClientRect();
    const topRel = cr.top - sr.top;
    const bottomRel = cr.bottom - sr.top;
    const leftRel = cr.left - sr.left;
    const rightRel = cr.right - sr.left;

    // Upper-center-right ledge of card (between title/badge and status icons)
    const ledgeY = Math.max(headerH - 4, Math.min(maxY, topRel - ghostH * 0.42));
    const rightCornerX = Math.max(8, Math.min(maxX, rightRel - ghostW - 6));
    const centerRightX = Math.max(8, Math.min(maxX, leftRel + cr.width * 0.54));

    if (ledgeY >= headerH - 6 && ledgeY <= maxY) {
      points.push({ x: centerRightX, y: ledgeY, kind: "perch" });
      points.push({ x: rightCornerX, y: Math.min(maxY, bottomRel - ghostH + 4), kind: "edge" });
    }
  });

  return points;
}

export function WindowMascotOverlay({
  settings,
  theme,
  compact,
}: WindowMascotOverlayProps) {
  const layerRef = useRef<HTMLDivElement | null>(null);
  const sizePx = mascotSizePx(settings.size, "window", compact);
  const heightPx = Math.round(sizePx * (72 / 64));

  const [pos, setPos] = useState<{ x: number; y: number }>({ x: 340, y: 260 });
  const [state, setState] = useState<MascotState>("idle");
  const [blinking, setBlinking] = useState(false);
  const [facing, setFacing] = useState<-1 | 1>(1);
  const [look, setLook] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  const [peekSide, setPeekSide] = useState<-1 | 1>(1);

  const posRef = useRef(pos);
  posRef.current = pos;
  const stateRef = useRef(state);
  stateRef.current = state;
  const settingsRef = useRef(settings);
  settingsRef.current = settings;
  const lastActivityRef = useRef<number>(Date.now());
  const stateTimerRef = useRef<number | null>(null);
  const rafRef = useRef<number | null>(null);
  const hiddenRef = useRef<boolean>(document.hidden);

  const clearMotion = useCallback(() => {
    if (rafRef.current !== null) {
      cancelAnimationFrame(rafRef.current);
      rafRef.current = null;
    }
    if (stateTimerRef.current !== null) {
      window.clearTimeout(stateTimerRef.current);
      stateTimerRef.current = null;
    }
  }, []);

  // Place ghost initially in a quiet bottom-right corner
  useEffect(() => {
    const shell = layerRef.current?.parentElement;
    if (!shell) return;
    const rect = shell.getBoundingClientRect();
    const x = Math.max(8, rect.width - sizePx - 14);
    const y = Math.max(40, rect.height - heightPx - 32);
    setPos({ x, y });
    posRef.current = { x, y };
  }, [sizePx, heightPx, compact]);

  // Keep ghost inside bounds on window resize
  useEffect(() => {
    const onResize = () => {
      const shell = layerRef.current?.parentElement;
      if (!shell) return;
      const r = shell.getBoundingClientRect();
      setPos((prev) => ({
        x: Math.max(-sizePx * 0.25, Math.min(r.width - sizePx * 0.75, prev.x)),
        y: Math.max(32, Math.min(r.height - heightPx - 26, prev.y)),
      }));
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, [sizePx, heightPx]);

  // Autonomous state machine
  const scheduleNext = useCallback(
    (delayMs: number) => {
      if (stateTimerRef.current !== null) {
        window.clearTimeout(stateTimerRef.current);
      }
      stateTimerRef.current = window.setTimeout(() => {
        if (hiddenRef.current) {
          scheduleNext(2000);
          return;
        }
        const curSettings = settingsRef.current;
        const idleMs = Date.now() - lastActivityRef.current;
        const decision = decideNextAutonomousState(stateRef.current, idleMs, curSettings);

        if (decision.shouldMove) {
          const shell = layerRef.current?.parentElement;
          if (!shell) {
            scheduleNext(2000);
            return;
          }
          const waypoints = collectWindowWaypoints(shell, sizePx, heightPx);
          if (waypoints.length === 0) {
            scheduleNext(2500);
            return;
          }

          // Pick a waypoint meaningfully away from current spot
          const cur = posRef.current;
          const candidates = waypoints.filter(
            (w) => Math.hypot(w.x - cur.x, w.y - cur.y) > 40,
          );
          const pool = candidates.length > 0 ? candidates : waypoints;
          const target = pool[Math.floor(Math.random() * pool.length)];

          const dx = target.x - cur.x;
          const dy = target.y - cur.y;
          const dist = Math.hypot(dx, dy);
          const pxPerSec = 58 * mascotSpeedFactor(curSettings.speed);
          const duration = Math.max(700, Math.min(4200, (dist / pxPerSec) * 1000));

          const dir: -1 | 1 = dx >= 0 ? 1 : -1;
          setFacing(dir);
          setLook({ x: dx >= 0 ? 0.65 : -0.65, y: dy > 20 ? 0.35 : dy < -20 ? -0.35 : 0 });
          setState("move");

          const startX = cur.x;
          const startY = cur.y;
          const startTime = performance.now();

          const step = (now: number) => {
            if (hiddenRef.current) {
              rafRef.current = null;
              setState("idle");
              scheduleNext(2000);
              return;
            }
            const t = Math.min(1, (now - startTime) / duration);
            const e = easeInOutSine(t);
            const nx = startX + dx * e;
            const ny = startY + dy * e;
            setPos({ x: nx, y: ny });
            posRef.current = { x: nx, y: ny };

            if (t < 1) {
              rafRef.current = requestAnimationFrame(step);
            } else {
              rafRef.current = null;
              setLook({ x: 0, y: 0 });
              if (target.kind === "peek_left") {
                setPeekSide(1);
                setLook({ x: 0.85, y: 0 });
                setState("peek");
                scheduleNext(randBetween(2600, 4400));
              } else if (target.kind === "peek_right") {
                setPeekSide(-1);
                setLook({ x: -0.85, y: 0 });
                setState("peek");
                scheduleNext(randBetween(2600, 4400));
              } else if (target.kind === "perch" || target.kind === "corner") {
                setState("squash");
                scheduleNext(580);
              } else {
                setState("idle");
                scheduleNext(randBetween(3000, 6200));
              }
            }
          };

          rafRef.current = requestAnimationFrame(step);
        } else {
          if (decision.nextState === "peek") {
            setPeekSide(Math.random() < 0.5 ? -1 : 1);
          } else if (decision.nextState === "curious") {
            const d: -1 | 1 = Math.random() < 0.5 ? -1 : 1;
            setFacing(d);
            setLook({ x: d * 0.75, y: randBetween(-0.3, 0.3) });
          } else {
            setLook({ x: 0, y: 0 });
          }
          setState(decision.nextState);
          scheduleNext(decision.durationMs);
        }
      }, delayMs);
    },
    [sizePx, heightPx],
  );

  // Start / pause lifecycle & visibility handling
  useEffect(() => {
    const onVisibility = () => {
      hiddenRef.current = document.hidden;
      if (document.hidden) {
        clearMotion();
      } else {
        lastActivityRef.current = Date.now();
        scheduleNext(randBetween(1400, 2800));
      }
    };
    document.addEventListener("visibilitychange", onVisibility);
    scheduleNext(randBetween(1600, 3200));

    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      clearMotion();
    };
  }, [clearMotion, scheduleNext]);

  // Natural blinking loop (pauses during sleep or hidden window)
  useEffect(() => {
    let blinkTimer: number | null = null;
    let openTimer: number | null = null;

    const queueBlink = () => {
      blinkTimer = window.setTimeout(() => {
        if (!hiddenRef.current && stateRef.current !== "sleep") {
          setBlinking(true);
          openTimer = window.setTimeout(() => {
            setBlinking(false);
            // Occasional playful double blink
            if (Math.random() < 0.2) {
              openTimer = window.setTimeout(() => {
                setBlinking(true);
                openTimer = window.setTimeout(() => {
                  setBlinking(false);
                  queueBlink();
                }, 115);
              }, 140);
              return;
            }
            queueBlink();
          }, 125);
        } else {
          queueBlink();
        }
      }, randBetween(2600, 6200));
    };

    queueBlink();
    return () => {
      if (blinkTimer !== null) window.clearTimeout(blinkTimer);
      if (openTimer !== null) window.clearTimeout(openTimer);
    };
  }, []);

  // Gentle cursor eye-tracking & proximity curiosity
  useEffect(() => {
    if (!settings.reactToCursor) {
      setLook({ x: 0, y: 0 });
      return;
    }

    let lastMove = 0;
    const onMouseMove = (e: MouseEvent) => {
      const now = performance.now();
      if (now - lastMove < 75) return;
      lastMove = now;

      const shell = layerRef.current?.parentElement;
      if (!shell) return;
      const sr = shell.getBoundingClientRect();
      const mx = e.clientX - sr.left;
      const my = e.clientY - sr.top;
      const gx = posRef.current.x + sizePx / 2;
      const gy = posRef.current.y + heightPx / 2;

      const dx = mx - gx;
      const dy = my - gy;
      const dist = Math.hypot(dx, dy);

      if (dist < 140 && stateRef.current !== "sleep" && stateRef.current !== "move") {
        setLook({
          x: Math.max(-1, Math.min(1, dx / 70)),
          y: Math.max(-1, Math.min(1, dy / 70)),
        });
        if (dist < 56 && stateRef.current === "idle") {
          lastActivityRef.current = Date.now();
          setFacing(dx >= 0 ? 1 : -1);
          setState("curious");
          scheduleNext(2200);
        }
      }
    };

    window.addEventListener("mousemove", onMouseMove, { passive: true });
    return () => window.removeEventListener("mousemove", onMouseMove);
  }, [settings.reactToCursor, sizePx, heightPx, scheduleNext]);

  // React subtly to AI Usage Monitor app events (refresh start / success / error)
  useEffect(() => {
    if (!settings.reactToAppEvents) return;
    let unlisten: (() => void) | undefined;

    listen<MascotAppEvent>("mascot-app-event", (event) => {
      if (hiddenRef.current || stateRef.current === "move") return;
      lastActivityRef.current = Date.now();
      const reaction = reactionForAppEvent(event.payload);
      setState(reaction.state);
      scheduleNext(reaction.durationMs);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      unlisten?.();
    };
  }, [settings.reactToAppEvents, scheduleNext]);

  const handleClick = (e: React.MouseEvent) => {
    e.stopPropagation();
    lastActivityRef.current = Date.now();
    clearMotion();
    const reaction = pickClickReaction(stateRef.current);
    setState(reaction.state);
    scheduleNext(reaction.durationMs);
  };

  return (
    <div ref={layerRef} className="window-mascot-layer">
      <div
        className="window-mascot-actor"
        style={{
          transform: `translate3d(${Math.round(pos.x)}px, ${Math.round(pos.y)}px, 0)`,
        }}
        onClick={handleClick}
        role="button"
        tabIndex={-1}
        aria-label="Mascote"
      >
        <GhostSvg
          state={state}
          blinking={blinking}
          facing={facing}
          lookX={look.x}
          lookY={look.y}
          sizePx={sizePx}
          theme={theme}
          peekSide={peekSide}
        />
      </div>
    </div>
  );
}
