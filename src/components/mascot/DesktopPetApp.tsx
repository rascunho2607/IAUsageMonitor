import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState } from "react";
import type {
  AppSettings,
  CursorPoint,
  MascotSettings,
  MonitorWorkArea,
} from "../../types";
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

const DEFAULT_MASCOT: MascotSettings = {
  mode: "desktop",
  speed: "normal",
  size: "medium",
  movementPaused: false,
  reactToCursor: true,
  reactToAppEvents: true,
  randomBehaviors: true,
  desktopX: null,
  desktopY: null,
};

function pickDesktopWaypoint(
  areas: MonitorWorkArea[],
  curX: number,
  curY: number,
  winW: number,
  winH: number,
): MascotWaypoint {
  if (areas.length === 0) {
    return { x: curX + randBetween(-140, 140), y: curY + randBetween(-60, 60), kind: "open" };
  }

  // Usually roam on current monitor (78%) and occasionally cross to another monitor (22%)
  const currentMon =
    areas.find(
      (m) => curX + winW / 2 >= m.left && curX + winW / 2 <= m.right && curY + winH / 2 >= m.top && curY + winH / 2 <= m.bottom,
    ) ??
    areas.find((m) => m.isPrimary) ??
    areas[0];

  const targetMon =
    areas.length > 1 && Math.random() < 0.22
      ? areas[Math.floor(Math.random() * areas.length)]
      : currentMon;

  const minX = targetMon.left;
  const maxX = Math.max(minX, targetMon.right - winW);
  const minY = targetMon.top;
  const maxY = Math.max(minY, targetMon.bottom - winH);

  const roll = Math.random();
  // 42% stroll / sit along the bottom of the screen (right above Windows taskbar)
  if (roll < 0.42) {
    const stepX = Math.max(
      minX + 12,
      Math.min(maxX - 12, curX + randBetween(-340, 340)),
    );
    return { x: Math.round(stepX), y: maxY, kind: "bottom" };
  }
  // 22% explore near left or right screen edges / peek
  if (roll < 0.64) {
    const leftEdge = Math.random() < 0.5;
    return {
      x: leftEdge ? minX : maxX,
      y: Math.round(randBetween(minY + 40, Math.max(minY + 40, maxY - 20))),
      kind: leftEdge ? "peek_left" : "peek_right",
    };
  }
  // 16% cozy bottom corner rest
  if (roll < 0.80) {
    const rightCorner = Math.random() < 0.65;
    return {
      x: rightCorner ? Math.max(minX, maxX - 18) : minX + 18,
      y: maxY,
      kind: "corner",
    };
  }
  // 20% gentle float over open desktop / windows (staying within reasonable reach)
  const targetX = Math.max(minX + 20, Math.min(maxX - 20, curX + randBetween(-280, 280)));
  const targetY = Math.max(minY + 30, Math.min(maxY - 20, curY + randBetween(-180, 180)));
  return { x: Math.round(targetX), y: Math.round(targetY), kind: "open" };
}

/**
 * Independent transparent Desktop Pet root rendered in the `mascot-pet` Tauri window.
 * Reuses the exact same GhostSvg + mascotEngine + settings as Window Mode.
 */
export function DesktopPetApp() {
  const [mascot, setMascot] = useState<MascotSettings>(DEFAULT_MASCOT);
  const [themeSetting, setThemeSetting] = useState<"light" | "dark" | "auto">("auto");
  const [systemTheme, setSystemTheme] = useState<"light" | "dark">("dark");

  const [state, setState] = useState<MascotState>("idle");
  const [blinking, setBlinking] = useState(false);
  const [facing, setFacing] = useState<-1 | 1>(1);
  const [look, setLook] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  const [peekSide, setPeekSide] = useState<-1 | 1>(1);
  const [isDragging, setIsDragging] = useState(false);

  const posRef = useRef<{ x: number; y: number }>({ x: 600, y: 600 });
  const winSizeRef = useRef<{ w: number; h: number }>({ w: 94, h: 104 });
  const areasRef = useRef<MonitorWorkArea[]>([]);
  const stateRef = useRef<MascotState>(state);
  stateRef.current = state;
  const mascotRef = useRef<MascotSettings>(mascot);
  mascotRef.current = mascot;
  const draggingRef = useRef<boolean>(false);
  const lastActivityRef = useRef<number>(Date.now());
  const stateTimerRef = useRef<number | null>(null);
  const moveIntervalRef = useRef<number | null>(null);

  const resolvedTheme: "light" | "dark" =
    themeSetting === "auto" ? systemTheme : themeSetting;
  const sizePx = mascotSizePx(mascot.size, "desktop");

  // Mark document root transparent for WebView2
  useEffect(() => {
    document.documentElement.classList.add("pet-window-root");
    return () => document.documentElement.classList.remove("pet-window-root");
  }, []);

  // Load initial settings, theme, monitors, and current window position
  useEffect(() => {
    invoke<AppSettings>("get_settings")
      .then((s) => {
        setMascot(s.mascot ?? DEFAULT_MASCOT);
        setThemeSetting(s.theme);
      })
      .catch(() => {});

    invoke<string>("get_system_theme")
      .then((t) => setSystemTheme(t === "light" ? "light" : "dark"))
      .catch(() => {});

    invoke<MonitorWorkArea[]>("get_monitor_work_areas")
      .then((areas) => {
        areasRef.current = areas;
      })
      .catch(() => {});

    const syncRect = () => {
      invoke<[number, number, number, number] | null>("get_pet_rect")
        .then((rect) => {
          if (rect) {
            posRef.current = { x: rect[0], y: rect[1] };
            winSizeRef.current = { w: rect[2], h: rect[3] };
          }
        })
        .catch(() => {});
    };
    syncRect();

    const win = getCurrentWindow();
    let unlistenSettings: (() => void) | undefined;
    let unlistenTheme: (() => void) | undefined;

    listen<AppSettings>("mascot-settings-updated", (ev) => {
      setMascot(ev.payload.mascot ?? DEFAULT_MASCOT);
      setThemeSetting(ev.payload.theme);
      setTimeout(syncRect, 120);
    }).then((fn) => {
      unlistenSettings = fn;
    });

    win
      .onThemeChanged(({ payload }) => {
        setSystemTheme(payload === "light" ? "light" : "dark");
      })
      .then((fn) => {
        unlistenTheme = fn;
      })
      .catch(() => {});

    return () => {
      unlistenSettings?.();
      unlistenTheme?.();
    };
  }, []);

  const clearMotion = useCallback(() => {
    if (moveIntervalRef.current !== null) {
      window.clearInterval(moveIntervalRef.current);
      moveIntervalRef.current = null;
    }
    if (stateTimerRef.current !== null) {
      window.clearTimeout(stateTimerRef.current);
      stateTimerRef.current = null;
    }
  }, []);

  // Shared autonomous state machine driving desktop roaming
  const scheduleNext = useCallback((delayMs: number) => {
    if (stateTimerRef.current !== null) {
      window.clearTimeout(stateTimerRef.current);
    }
    stateTimerRef.current = window.setTimeout(async () => {
      if (draggingRef.current) return;
      const curSettings = mascotRef.current;
      const idleMs = Date.now() - lastActivityRef.current;
      const decision = decideNextAutonomousState(stateRef.current, idleMs, curSettings);

      if (decision.shouldMove) {
        // Refresh monitor work areas in case monitors changed
        try {
          const freshAreas = await invoke<MonitorWorkArea[]>("get_monitor_work_areas");
          if (freshAreas.length > 0) areasRef.current = freshAreas;
        } catch {
          // keep cached areas
        }

        const cur = posRef.current;
        const { w, h } = winSizeRef.current;
        const target = pickDesktopWaypoint(areasRef.current, cur.x, cur.y, w, h);

        const dx = target.x - cur.x;
        const dy = target.y - cur.y;
        const dist = Math.hypot(dx, dy);
        if (dist < 16) {
          setState("idle");
          scheduleNext(randBetween(2500, 5000));
          return;
        }

        const pxPerSec = 90 * mascotSpeedFactor(curSettings.speed);
        const duration = Math.max(950, Math.min(6200, (dist / pxPerSec) * 1000));

        const dir: -1 | 1 = dx >= 0 ? 1 : -1;
        setFacing(dir);
        setLook({ x: dir * 0.7, y: dy > 35 ? 0.35 : dy < -35 ? -0.35 : 0 });
        setState("move");

        const startX = cur.x;
        const startY = cur.y;
        const startTime = performance.now();

        if (moveIntervalRef.current !== null) {
          window.clearInterval(moveIntervalRef.current);
        }

        // Timer-driven ~45fps glide works reliably even when WebView2 throttles rAF on non-activated windows
        moveIntervalRef.current = window.setInterval(() => {
          if (draggingRef.current || mascotRef.current.movementPaused) {
            if (moveIntervalRef.current !== null) {
              window.clearInterval(moveIntervalRef.current);
              moveIntervalRef.current = null;
            }
            if (!draggingRef.current) {
              setState("idle");
              scheduleNext(2400);
            }
            return;
          }

          const now = performance.now();
          const t = Math.min(1, (now - startTime) / duration);
          const e = easeInOutSine(t);
          const nx = Math.round(startX + dx * e);
          const ny = Math.round(startY + dy * e);

          posRef.current = { x: nx, y: ny };
          invoke("move_pet_window", { x: nx, y: ny }).catch(() => {});

          if (t >= 1) {
            if (moveIntervalRef.current !== null) {
              window.clearInterval(moveIntervalRef.current);
              moveIntervalRef.current = null;
            }
            setLook({ x: 0, y: 0 });
            invoke("save_pet_position", { x: nx, y: ny }).catch(() => {});

            if (target.kind === "peek_left") {
              setPeekSide(1);
              setLook({ x: 0.85, y: 0 });
              setState("peek");
              scheduleNext(randBetween(2800, 4800));
            } else if (target.kind === "peek_right") {
              setPeekSide(-1);
              setLook({ x: -0.85, y: 0 });
              setState("peek");
              scheduleNext(randBetween(2800, 4800));
            } else if (target.kind === "bottom" || target.kind === "corner") {
              setState("squash");
              scheduleNext(600);
            } else {
              setState("idle");
              scheduleNext(randBetween(3500, 7000));
            }
          }
        }, 22);
      } else {
        if (decision.nextState === "peek") {
          setPeekSide(Math.random() < 0.5 ? -1 : 1);
        } else if (decision.nextState === "curious") {
          const d: -1 | 1 = Math.random() < 0.5 ? -1 : 1;
          setFacing(d);
          setLook({ x: d * 0.75, y: randBetween(-0.25, 0.25) });
        } else {
          setLook({ x: 0, y: 0 });
        }
        setState(decision.nextState);
        scheduleNext(decision.durationMs);
      }
    }, delayMs);
  }, []);

  useEffect(() => {
    scheduleNext(randBetween(1400, 2800));
    return clearMotion;
  }, [clearMotion, scheduleNext]);

  // Natural blinking loop (pauses when sleeping)
  useEffect(() => {
    let blinkTimer: number | null = null;
    let openTimer: number | null = null;

    const queueBlink = () => {
      blinkTimer = window.setTimeout(() => {
        if (stateRef.current !== "sleep" && !draggingRef.current) {
          setBlinking(true);
          openTimer = window.setTimeout(() => {
            setBlinking(false);
            queueBlink();
          }, 125);
        } else {
          queueBlink();
        }
      }, randBetween(2600, 6000));
    };

    queueBlink();
    return () => {
      if (blinkTimer !== null) window.clearTimeout(blinkTimer);
      if (openTimer !== null) window.clearTimeout(openTimer);
    };
  }, []);

  // Low-overhead global cursor proximity awareness (disabled during sleep or drag)
  useEffect(() => {
    if (!mascot.reactToCursor) {
      setLook({ x: 0, y: 0 });
      return;
    }

    const id = window.setInterval(async () => {
      if (draggingRef.current || stateRef.current === "sleep" || stateRef.current === "move") {
        return;
      }
      try {
        const pt = await invoke<CursorPoint | null>("get_cursor_position");
        if (!pt) return;
        const cx = posRef.current.x + winSizeRef.current.w / 2;
        const cy = posRef.current.y + winSizeRef.current.h / 2;
        const dx = pt.x - cx;
        const dy = pt.y - cy;
        const dist = Math.hypot(dx, dy);

        if (dist < 260) {
          setLook({
            x: Math.max(-1, Math.min(1, dx / 130)),
            y: Math.max(-1, Math.min(1, dy / 130)),
          });
          if (dist < 95 && stateRef.current === "idle") {
            lastActivityRef.current = Date.now();
            setFacing(dx >= 0 ? 1 : -1);
            setState("curious");
            scheduleNext(2200);
          }
        } else if (stateRef.current === "idle" || stateRef.current === "sit") {
          setLook({ x: 0, y: 0 });
        }
      } catch {
        // ignore
      }
    }, 240);

    return () => window.clearInterval(id);
  }, [mascot.reactToCursor, scheduleNext]);

  // React to AI Usage Monitor events even while main window is hidden in tray
  useEffect(() => {
    if (!mascot.reactToAppEvents) return;
    let unlisten: (() => void) | undefined;

    listen<MascotAppEvent>("mascot-app-event", (event) => {
      if (draggingRef.current || stateRef.current === "move") return;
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
  }, [mascot.reactToAppEvents, scheduleNext]);

  // Smooth non-focus-stealing pointer drag & click reaction
  const dragOriginRef = useRef<{
    cursorX: number;
    cursorY: number;
    winX: number;
    winY: number;
    moved: boolean;
  } | null>(null);

  const handlePointerDown = async (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    lastActivityRef.current = Date.now();

    let cursorX = e.screenX;
    let cursorY = e.screenY;
    try {
      const pt = await invoke<CursorPoint | null>("get_cursor_position");
      if (pt) {
        cursorX = pt.x;
        cursorY = pt.y;
      }
      const rect = await invoke<[number, number, number, number] | null>("get_pet_rect");
      if (rect) {
        posRef.current = { x: rect[0], y: rect[1] };
        winSizeRef.current = { w: rect[2], h: rect[3] };
      }
    } catch {
      // fallback to screenX/Y
    }

    dragOriginRef.current = {
      cursorX,
      cursorY,
      winX: posRef.current.x,
      winY: posRef.current.y,
      moved: false,
    };
  };

  const handlePointerMove = async (e: React.PointerEvent<HTMLDivElement>) => {
    const origin = dragOriginRef.current;
    if (!origin) return;

    let curX = e.screenX;
    let curY = e.screenY;
    try {
      const pt = await invoke<CursorPoint | null>("get_cursor_position");
      if (pt) {
        curX = pt.x;
        curY = pt.y;
      }
    } catch {
      // fallback
    }

    const dx = curX - origin.cursorX;
    const dy = curY - origin.cursorY;

    if (!origin.moved && Math.hypot(dx, dy) > 5) {
      origin.moved = true;
      draggingRef.current = true;
      setIsDragging(true);
      clearMotion();
      setState("dragging");
    }

    if (origin.moved) {
      const nx = Math.round(origin.winX + dx);
      const ny = Math.round(origin.winY + dy);
      posRef.current = { x: nx, y: ny };
      invoke("move_pet_window", { x: nx, y: ny }).catch(() => {});
    }
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    const origin = dragOriginRef.current;
    if (!origin) return;
    dragOriginRef.current = null;
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }

    lastActivityRef.current = Date.now();
    if (origin.moved) {
      draggingRef.current = false;
      setIsDragging(false);
      invoke("save_pet_position", {
        x: posRef.current.x,
        y: posRef.current.y,
      }).catch(() => {});
      setState("squash");
      scheduleNext(600);
    } else {
      clearMotion();
      const reaction = pickClickReaction(stateRef.current);
      setState(reaction.state);
      scheduleNext(reaction.durationMs);
    }
  };

  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    lastActivityRef.current = Date.now();
    invoke("show_pet_context_menu").catch(() => {});
  };

  return (
    <div
      className={`desktop-pet-viewport ${isDragging ? "is-dragging" : ""}`}
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onPointerCancel={handlePointerUp}
      onContextMenu={handleContextMenu}
    >
      <GhostSvg
        state={state}
        blinking={blinking}
        facing={facing}
        lookX={look.x}
        lookY={look.y}
        sizePx={sizePx}
        theme={resolvedTheme}
        peekSide={peekSide}
      />
    </div>
  );
}
