import { useId } from "react";

/** Drawn here, so no picture of any game is distributed with GummiHub. */
export const SCENES = [
  "night",
  "crimson",
  "island",
  "falls",
  "aurora",
  "dusk",
  "crystal",
  "clouds",
] as const;
export type Scene = (typeof SCENES)[number];

interface Palette {
  sky: [string, string, string];
  light: { x: number; y: number; r: number; color: string };
  stars: number;
}

const PALETTES: Record<Scene, Palette> = {
  night: {
    sky: ["#050b2a", "#0d2a6b", "#3a6fd0"],
    light: { x: 226, y: 52, r: 27, color: "#e8f3ff" },
    stars: 60,
  },
  crimson: {
    sky: ["#1b0620", "#6d1237", "#f0525a"],
    light: { x: 214, y: 66, r: 34, color: "#ffb3a0" },
    stars: 18,
  },
  island: {
    sky: ["#1b78d6", "#58b6f5", "#d5f3ff"],
    light: { x: 262, y: 34, r: 17, color: "#fffbe2" },
    stars: 0,
  },
  falls: {
    sky: ["#1f86c9", "#7cd0ee", "#eafbff"],
    light: { x: 60, y: 30, r: 14, color: "#ffffff" },
    stars: 0,
  },
  aurora: {
    sky: ["#030a1c", "#07304a", "#0f6a72"],
    light: { x: 70, y: 38, r: 10, color: "#dffcff" },
    stars: 70,
  },
  dusk: {
    sky: ["#2a1b62", "#b0487f", "#ffb765"],
    light: { x: 176, y: 112, r: 21, color: "#fff0b8" },
    stars: 24,
  },
  crystal: {
    sky: ["#0a0d33", "#3a2b8f", "#9d6bea"],
    light: { x: 160, y: 86, r: 40, color: "#d9c8ff" },
    stars: 45,
  },
  clouds: {
    sky: ["#3f5fc4", "#8fa6ee", "#ffe3ea"],
    light: { x: 92, y: 58, r: 20, color: "#ffffff" },
    stars: 0,
  },
};

/** Always the same for the same number. */
function random(seed: number) {
  let state = seed + 1;
  return () => {
    state = (state * 16807) % 2147483647;
    return state / 2147483647;
  };
}

/** A picture that someone chose, one of the scenes, or the scene that corresponds to `seed`. */
export function Cover({ cover, seed }: { cover?: string | null; seed: number }) {
  if (cover?.startsWith("data:")) return <img className="cover" src={cover} alt="" />;
  const named = SCENES.find((scene) => cover === `scene:${scene}`);
  return <Landscape scene={named ?? SCENES[seed % SCENES.length] ?? "night"} />;
}

export function Landscape({ scene }: { scene: Scene }) {
  const id = useId();
  const { sky, light, stars } = PALETTES[scene];
  const next = random(SCENES.indexOf(scene) * 97 + 11);
  return (
    <svg
      className="cover"
      viewBox="0 0 320 180"
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id={`${id}s`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor={sky[0]} />
          <stop offset="0.55" stopColor={sky[1]} />
          <stop offset="1" stopColor={sky[2]} />
        </linearGradient>
        <radialGradient id={`${id}g`}>
          <stop offset="0" stopColor={light.color} stopOpacity="0.75" />
          <stop offset="1" stopColor={light.color} stopOpacity="0" />
        </radialGradient>
        <linearGradient id={`${id}w`} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor={sky[2]} />
          <stop offset="1" stopColor={sky[0]} />
        </linearGradient>
      </defs>
      <rect width="320" height="180" fill={`url(#${id}s)`} />
      {Array.from({ length: stars }, (_, index) => (
        <circle
          key={index}
          cx={next() * 320}
          cy={next() * 110}
          r={0.35 + next() * 0.9}
          fill="#fff"
          opacity={0.35 + next() * 0.65}
        />
      ))}
      <circle cx={light.x} cy={light.y} r={light.r * 2.8} fill={`url(#${id}g)`} />
      <circle cx={light.x} cy={light.y} r={light.r} fill={light.color} />
      <Ground scene={scene} water={`url(#${id}w)`} />
    </svg>
  );
}

function Ground({ scene, water }: { scene: Scene; water: string }) {
  switch (scene) {
    case "night":
      return (
        <>
          <path d="M0 132q50-26 104-10t96-8 120 6v60H0z" fill="#12306b" />
          <Castle x={58} y={132} color="#081a45" lit="#ffd98a" />
          <path d="M0 150q70-22 150-6t170-10v46H0z" fill="#050f2c" />
        </>
      );
    case "crimson":
      return (
        <>
          <Clouds y={58} color="#ff8f86" opacity={0.28} />
          <path d="M0 138l44-26 38 20 52-34 48 30 60-24 78 34v42H0z" fill="#4a0f34" />
          <Castle x={92} y={142} color="#1d0719" lit="#ff9f7a" />
          <path d="M0 154q90-18 170-4t150-6v36H0z" fill="#12040f" />
        </>
      );
    case "island":
      return (
        <>
          <Clouds y={70} color="#ffffff" opacity={0.85} />
          <rect y="112" width="320" height="68" fill="#1687c9" />
          <path d="M0 124h320v8H0zM0 144h320v5H0z" fill="#5fd3ec" opacity="0.45" />
          <path d="M196 116q26-26 52-14t44 14z" fill="#2f8f5b" />
          <path d="M0 180v-34q46-14 98 2t96 32z" fill="#f4d9a0" />
          <Palm x={52} y={156} color="#1d6b41" trunk="#7a4f2c" />
        </>
      );
    case "falls":
      return (
        <>
          <path d="M0 64q60-14 128 4v112H0z" fill="#2c6f4c" />
          <path d="M320 50q-70-10-134 18v112h134z" fill="#235c41" />
          <path d="M120 70q38-12 74 0l8 110h-90z" fill="#d9f6ff" />
          <path d="M136 72v108M154 68v112M172 70v110" stroke="#8fd9ee" strokeWidth="4" />
          <path d="M0 152q80-12 160 0t160 0v28H0z" fill="#1f9fb4" />
          <path
            d="M0 78q34-22 70-8M320 66q-30-20-66-4"
            stroke="#53a56b"
            strokeWidth="12"
            fill="none"
          />
        </>
      );
    case "aurora":
      return (
        <>
          <path
            d="M0 74q60-50 124-14t196-34"
            stroke="#4dffc4"
            strokeWidth="26"
            opacity="0.32"
            fill="none"
          />
          <path
            d="M0 98q80-46 150-12t170-30"
            stroke="#6fd0ff"
            strokeWidth="16"
            opacity="0.32"
            fill="none"
          />
          <path d="M0 140l54-46 40 32 50-54 58 58 44-32 74 46v36H0z" fill="#0a2c3f" />
          <path d="M144 72l20 20-12 8-12-6-14 0zM54 94l16 13-14 4-10-4z" fill="#d6f6ff" />
          <Pines color="#03121c" />
        </>
      );
    case "dusk":
      return (
        <>
          <Clouds y={52} color="#ffd0b0" opacity={0.45} />
          <rect y="116" width="320" height="64" fill={water} opacity="0.85" />
          <path d="M150 122h52M158 132h36M144 143h64M162 155h28" stroke="#fff0b8" strokeWidth="3" />
          <path d="M0 118q30-22 66-10t52 10z" fill="#4c2559" />
          <path d="M320 180v-46q-34-6-62 12t-60 34z" fill="#2a1338" />
          <Palm x={286} y={150} color="#1c0c29" trunk="#1c0c29" />
        </>
      );
    case "crystal":
      return (
        <>
          <path d="M160 26l26 40v78l-26 24-26-24V66z" fill="#c9b6ff" />
          <path d="M160 26l26 40v78l-26 24z" fill="#8b6be0" />
          <path d="M160 26v142M134 66h52" stroke="#f3edff" strokeWidth="1.5" />
          <path
            d="M84 84l16 24v42l-16 14-16-14v-42zM238 76l18 28v46l-18 16-18-16v-46z"
            fill="#6f55c9"
          />
          <path d="M84 84l16 24v42l-16 14zM238 76l18 28v46l-18 16z" fill="#4a3799" />
          <path d="M0 158q80-16 160-2t160-4v28H0z" fill="#120e3a" />
        </>
      );
    case "clouds":
      return (
        <>
          <Castle x={168} y={124} color="#f4f6ff" lit="#7d92dc" />
          <Clouds y={108} color="#ffffff" opacity={0.95} />
          <Clouds y={140} color="#f3f0ff" opacity={1} />
          <rect y="158" width="320" height="22" fill="#f3f0ff" />
        </>
      );
  }
}

function Castle({ x, y, color, lit }: { x: number; y: number; color: string; lit: string }) {
  return (
    <g transform={`translate(${String(x)} ${String(y)})`}>
      <path
        d="M0 14v-40l7-16 7 16v10h10v-34l9-22 9 22v20h8v-44l10-28 10 28v44h8v-26l8-20 8 20v40h8v-14l6-14 6 14v44z"
        fill={color}
      />
      <path d="M31-34h4v8h-4zM58-58h4v9h-4zM58-34h4v9h-4zM84-22h4v8h-4zM5-14h4v7H5z" fill={lit} />
    </g>
  );
}

function Palm({ x, y, color, trunk }: { x: number; y: number; color: string; trunk: string }) {
  return (
    <g transform={`translate(${String(x)} ${String(y)})`} fill="none" strokeLinecap="round">
      <path d="M0 0q4-46 20-80" stroke={trunk} strokeWidth="6" />
      <path
        d="M20-80q-22-16-44 2M20-80q-14-26-36-26M20-80q8-26 32-24M20-80q24-10 40 10M20-80q12 6 16 28M20-80q-16 6-22 24"
        stroke={color}
        strokeWidth="7"
      />
    </g>
  );
}

function Pines({ color }: { color: string }) {
  return (
    <g fill={color}>
      {Array.from({ length: 21 }, (_, index) => {
        const height = 24 + ((index * 37) % 23);
        return (
          <path
            key={index}
            transform={`translate(${String(index * 16)} 168)`}
            d={`M0 ${String(-height)}l9 ${String(height)}h-18z`}
          />
        );
      })}
      <rect y="160" width="320" height="20" />
    </g>
  );
}

function Clouds({ y, color, opacity }: { y: number; color: string; opacity: number }) {
  return (
    <g fill={color} opacity={opacity} transform={`translate(0 ${String(y)})`}>
      <path d="M-20 26q6-18 26-14 8-20 32-10 20-10 30 10 22-2 24 14z" />
      <path d="M150 18q4-14 20-11 8-14 25-7 16-7 23 8 16-1 18 10z" />
      <path d="M244 34q8-18 26-13 12-16 32-4 20-4 24 17z" />
    </g>
  );
}
