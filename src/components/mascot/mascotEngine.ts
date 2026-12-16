import type { MascotSettings, MascotSize, MascotSpeed } from "../../types";

export type MascotState =
  | "idle"
  | "move"
  | "bounce"
  | "stretch"
  | "squash"
  | "curious"
  | "surprised"
  | "confused"
  | "sleep"
  | "wake_up"
  | "spin"
  | "peek"
  | "sit"
  | "dragging";

export type MascotAppEvent = "refresh_start" | "refresh_success" | "refresh_error";

export interface MascotWaypoint {
  x: number;
  y: number;
  kind: "edge" | "corner" | "perch" | "peek_left" | "peek_right" | "bottom" | "open";
}

export function mascotSpeedFactor(speed: MascotSpeed): number {
  switch (speed) {
    case "slow":
      return 0.6;
    case "fast":
      return 1.55;
    default:
      return 1.0;
  }
}

export function mascotSizePx(size: MascotSize, surface: "window" | "desktop", compact = false): number {
  if (surface === "desktop") {
    switch (size) {
      case "small":
        return 56;
      case "large":
        return 86;
      default:
        return 70;
    }
  }
  const base = size === "small" ? 30 : size === "large" ? 44 : 36;
  return compact ? Math.round(base * 0.78) : base;
}

export function randBetween(min: number, max: number): number {
  return min + Math.random() * (max - min);
}

/**
 * Picks the next organic autonomous behavior state given current state, idle duration,
 * and user settings. Designed so the ghost rests peacefully ~45% of the time rather than
 * moving constantly.
 */
export function decideNextAutonomousState(
  current: MascotState,
  idleMs: number,
  settings: MascotSettings,
): { nextState: MascotState; durationMs: number; shouldMove: boolean } {
  const speed = mascotSpeedFactor(settings.speed);
  const scaleDur = (ms: number) => Math.max(900, Math.round(ms / Math.sqrt(speed)));

  // After a nap, wake up smoothly
  if (current === "sleep") {
    return { nextState: "wake_up", durationMs: 1150, shouldMove: false };
  }

  // Right after waking up or finishing a brief reaction, settle into calm idle
  if (
    current === "wake_up" ||
    current === "bounce" ||
    current === "stretch" ||
    current === "squash" ||
    current === "spin" ||
    current === "surprised" ||
    current === "confused"
  ) {
    return {
      nextState: "idle",
      durationMs: scaleDur(randBetween(3200, 6800)),
      shouldMove: false,
    };
  }

  // Fall asleep naturally after extended quiet inactivity (~50 seconds)
  if (idleMs > 50_000 && Math.random() < 0.45) {
    return {
      nextState: "sleep",
      durationMs: randBetween(14_000, 26_000),
      shouldMove: false,
    };
  }

  const roll = Math.random();

  // If movement is paused, stay in calm stationary states + optional playful tricks
  if (settings.movementPaused) {
    if (settings.randomBehaviors && roll < 0.22) {
      const tricks: MascotState[] = ["curious", "stretch", "bounce", "spin"];
      const pick = tricks[Math.floor(Math.random() * tricks.length)];
      return {
        nextState: pick,
        durationMs: pick === "curious" ? randBetween(2400, 4200) : 980,
        shouldMove: false,
      };
    }
    return {
      nextState: roll < 0.65 ? "idle" : "sit",
      durationMs: randBetween(4000, 8000),
      shouldMove: false,
    };
  }

  // Weighted organic behavior distribution:
  // ~38% gentle roam, ~30% calm float/sit, ~14% curious observation, ~18% playful tricks/peek
  if (roll < 0.38) {
    return { nextState: "move", durationMs: 0, shouldMove: true };
  }
  if (roll < 0.56) {
    return {
      nextState: "idle",
      durationMs: scaleDur(randBetween(3500, 7500)),
      shouldMove: false,
    };
  }
  if (roll < 0.70) {
    return {
      nextState: "sit",
      durationMs: scaleDur(randBetween(4500, 9000)),
      shouldMove: false,
    };
  }
  if (roll < 0.84) {
    return {
      nextState: "curious",
      durationMs: scaleDur(randBetween(2600, 4600)),
      shouldMove: false,
    };
  }

  if (settings.randomBehaviors) {
    const playful: MascotState[] = ["bounce", "stretch", "spin", "peek"];
    const pick = playful[Math.floor(Math.random() * playful.length)];
    return {
      nextState: pick,
      durationMs: pick === "peek" ? scaleDur(randBetween(2800, 4500)) : 950,
      shouldMove: false,
    };
  }

  return {
    nextState: "idle",
    durationMs: scaleDur(randBetween(3800, 6500)),
    shouldMove: false,
  };
}

/**
 * Picks a friendly reaction when the user clicks directly on the ghost.
 */
export function pickClickReaction(current: MascotState): {
  state: MascotState;
  durationMs: number;
} {
  if (current === "sleep") {
    return { state: "wake_up", durationMs: 1150 };
  }
  const reactions: { state: MascotState; durationMs: number }[] = [
    { state: "bounce", durationMs: 860 },
    { state: "spin", durationMs: 920 },
    { state: "surprised", durationMs: 740 },
    { state: "stretch", durationMs: 1100 },
  ];
  return reactions[Math.floor(Math.random() * reactions.length)];
}

/**
 * Maps an AI Usage Monitor lifecycle event to a discreet mascot reaction.
 */
export function reactionForAppEvent(event: MascotAppEvent): {
  state: MascotState;
  durationMs: number;
} {
  switch (event) {
    case "refresh_start":
      return { state: "curious", durationMs: 2600 };
    case "refresh_success":
      return { state: "bounce", durationMs: 860 };
    case "refresh_error":
      return { state: "confused", durationMs: 2600 };
  }
}

export function easeInOutSine(t: number): number {
  return -(Math.cos(Math.PI * t) - 1) / 2;
}
