/**
 * Vaporwave sunset scene theme backdrop.
 *
 * Recreates the Horizon stage from the Vaporwave Synth Sunset Studio template as a
 * full-window backdrop behind every pane: a deep dusk starfield, a horizontally sliced
 * sunset sun, low-poly mountain ridges, a receding neon perspective laser grid, and
 * wireframe palms. Everything is drawn in code (no images or external fonts).
 *
 * The template's Horizon controls are wired through props: the three atmosphere palettes,
 * the BPM Horizon-Speed dial (60–160, default 112), and the optional CRT scanline veil.
 * The grid scrolls at a velocity proportional to BPM, the sun and palms breathe gently,
 * and the pointer adds subtle parallax. Under prefers-reduced-motion the scene becomes a
 * still horizon; turning theme animations off removes it entirely (App unmounts it).
 */

import { onCleanup, onMount } from "solid-js";
import type { VaporwavePalette } from "../lib/types";
import {
  VAPORWAVE_DEFAULT_BPM,
  VAPORWAVE_PALETTES,
  clampVaporwaveBpm,
  type VaporwavePaletteColors,
} from "../lib/vaporwave";

interface VaporwaveSceneProps {
  palette: VaporwavePalette;
  bpm: number;
  scanlines: boolean;
  /** Theme-motion speed multiplier (1 = normal). */
  speed: number;
}

interface Star {
  /** Normalized x across the window (0–1). */
  x: number;
  /** Normalized y in the sky above the horizon (0–1). */
  y: number;
  size: number;
  phase: number;
  freq: number;
  bright: number;
  alt: boolean;
}

interface RidgePoint {
  x: number;
  h: number;
}

interface Point {
  x: number;
  y: number;
}

const TAU = Math.PI * 2;
const GRID_ROWS = 16;
/* Perspective cells travelled per second at the reference 112 BPM and 100% motion. */
const GRID_RATE = 2.15;
const SUN_SLICES: readonly (readonly [number, number])[] = [
  [0.44, 0.014],
  [0.52, 0.022],
  [0.605, 0.03],
  [0.695, 0.04],
  [0.79, 0.052],
  [0.885, 0.066],
];

function mulberry32(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function parseHex(hex: string): [number, number, number] {
  const value = hex.replace("#", "");
  const full =
    value.length === 3
      ? value
          .split("")
          .map((part) => part + part)
          .join("")
      : value.padEnd(6, "0");
  const number = Number.parseInt(full.slice(0, 6), 16);
  if (!Number.isFinite(number)) return [255, 255, 255];
  return [(number >> 16) & 255, (number >> 8) & 255, number & 255];
}

function rgba(hex: string, alpha: number): string {
  const [r, g, b] = parseHex(hex);
  return `rgba(${r}, ${g}, ${b}, ${Math.max(0, Math.min(1, alpha))})`;
}

function buildStars(count: number): Star[] {
  const rng = mulberry32(0x5eed5a7);
  const stars: Star[] = [];
  for (let index = 0; index < count; index += 1) {
    stars.push({
      x: rng(),
      y: 0.03 + rng() * 0.88,
      size: 0.55 + rng() * 1.35,
      phase: rng() * TAU,
      freq: 0.55 + rng() * 1.5,
      bright: 0.38 + rng() * 0.62,
      alt: rng() < 0.16,
    });
  }
  return stars;
}

/**
 * A jagged low-poly ridge that dips near the sun so the sunset stays readable, then
 * rises toward the edges. The dip centre is normalized to the window width.
 */
function buildRidge(
  seed: number,
  points: number,
  dipCenter: number,
  dipWidth: number,
): RidgePoint[] {
  const rng = mulberry32(seed);
  const ridge: RidgePoint[] = [];
  for (let index = 0; index <= points; index += 1) {
    const x = index / points;
    const distance = Math.abs(x - dipCenter) / dipWidth;
    const dip = 0.14 + 0.86 * Math.min(1, distance);
    const jagged = index % 2 === 0 ? 0.58 + rng() * 0.42 : 0.28 + rng() * 0.32;
    ridge.push({ x, h: Math.max(0.06, jagged * dip) });
  }
  return ridge;
}

function cubicPoint(p0: Point, p1: Point, p2: Point, p3: Point, t: number): Point {
  const u = 1 - t;
  const a = u * u * u;
  const b = 3 * u * u * t;
  const c = 3 * u * t * t;
  const d = t * t * t;
  return {
    x: a * p0.x + b * p1.x + c * p2.x + d * p3.x,
    y: a * p0.y + b * p1.y + c * p2.y + d * p3.y,
  };
}

function cubicTangent(p0: Point, p1: Point, p2: Point, p3: Point, t: number): Point {
  const u = 1 - t;
  return {
    x:
      3 * u * u * (p1.x - p0.x) +
      6 * u * t * (p2.x - p1.x) +
      3 * t * t * (p3.x - p2.x),
    y:
      3 * u * u * (p1.y - p0.y) +
      6 * u * t * (p2.y - p1.y) +
      3 * t * t * (p3.y - p2.y),
  };
}

export function VaporwaveScene(props: VaporwaveSceneProps) {
  let wrap!: HTMLDivElement;
  let canvas!: HTMLCanvasElement;

  onMount(() => {
    const context = canvas.getContext("2d");
    if (!context) return;
    const ctx: CanvasRenderingContext2D = context;

    let disposed = false;
    let frame = 0;
    let observer: ResizeObserver | null = null;
    let motionQuery: MediaQueryList | null = null;

    let widthCss = 0;
    let heightCss = 0;
    let dpr = 1;
    let stageLeftCss = 0;
    let stageWidthCss = 0;
    let horizonY = 0;
    let sunX = 0;
    let sunY = 0;
    let sunRadius = 0;
    let palmHeight = 0;
    let stars: Star[] = [];
    let ridgeFar: RidgePoint[] = [];
    let ridgeNear: RidgePoint[] = [];
    let layoutVersion = 0;

    let time = 0;
    let phase = 0;
    let pointerX = 0;
    let pointerY = 0;
    let targetX = 0;
    let targetY = 0;
    let lastTime = 0;
    let lastStaticKey = "";
    let reduceMotion = false;

    function mainPane(): HTMLElement | null {
      const shell = wrap.closest(".shell");
      return shell ? shell.querySelector<HTMLElement>(".main") : null;
    }

    function layout() {
      const rect = wrap.getBoundingClientRect();
      const nextDpr = window.devicePixelRatio || 1;
      // Snap the CSS box to a 4px grid so 100–200% Windows scaling maps to whole
      // device pixels (a fractional 4K/150% box blurs the canvas on compositing).
      const quantum = 4;
      const nextWidthCss = Math.max(320, Math.ceil(rect.width / quantum) * quantum);
      const nextHeightCss = Math.max(240, Math.ceil(rect.height / quantum) * quantum);
      const backingWidth = Math.max(1, Math.round(nextWidthCss * nextDpr));
      const backingHeight = Math.max(1, Math.round(nextHeightCss * nextDpr));
      if (canvas.width !== backingWidth || canvas.height !== backingHeight) {
        canvas.width = backingWidth;
        canvas.height = backingHeight;
      }
      canvas.style.width = `${nextWidthCss}px`;
      canvas.style.height = `${nextHeightCss}px`;
      dpr = nextDpr;
      widthCss = nextWidthCss;
      heightCss = nextHeightCss;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.imageSmoothingEnabled = true;

      const main = mainPane();
      const mainRect = main?.getBoundingClientRect();
      stageLeftCss = mainRect ? Math.max(0, Math.min(widthCss, mainRect.left)) : 0;
      const stageRightCss = mainRect
        ? Math.max(stageLeftCss, Math.min(widthCss, mainRect.right))
        : widthCss;
      stageWidthCss = stageRightCss - stageLeftCss;
      if (stageWidthCss < 300) {
        stageLeftCss = 0;
        stageWidthCss = widthCss;
      }

      horizonY = Math.round(heightCss * 0.62);
      sunRadius = Math.max(54, Math.min(stageWidthCss * 0.155, heightCss * 0.245));
      sunX = stageLeftCss + stageWidthCss * 0.5;
      sunY = horizonY - sunRadius * 0.42;
      palmHeight = Math.max(
        140,
        Math.min(heightCss * 0.42, stageWidthCss * 0.42, 420 * Math.max(0.75, heightCss / 860)),
      );

      const starCount = Math.max(
        54,
        Math.min(190, Math.round((widthCss * horizonY) / 13000)),
      );
      stars = buildStars(starCount);
      const sunNorm = sunX / Math.max(1, widthCss);
      ridgeFar = buildRidge(0x0fa57, 44, sunNorm, 0.23);
      ridgeNear = buildRidge(0x2a11, 30, sunNorm, 0.18);
      layoutVersion += 1;
      lastStaticKey = "";
    }

    function drawSky(colors: VaporwavePaletteColors) {
      const sky = ctx.createLinearGradient(0, 0, 0, horizonY);
      sky.addColorStop(0, colors.skyTop);
      sky.addColorStop(0.55, colors.skyMid);
      sky.addColorStop(1, colors.skyBottom);
      ctx.fillStyle = sky;
      ctx.fillRect(0, 0, widthCss, horizonY + 2);
    }

    function drawStars(colors: VaporwavePaletteColors) {
      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      for (const star of stars) {
        const twinkle = 0.42 + 0.58 * (0.5 + 0.5 * Math.sin(time * star.freq + star.phase));
        const x = star.x * widthCss + pointerX * (3 + star.size * 2);
        const y = star.y * horizonY * 0.94 + pointerY * 2;
        const radius = star.size * (0.85 + twinkle * 0.3);
        const color = star.alt ? colors.starAlt : colors.star;
        const alpha = star.bright * twinkle;
        ctx.fillStyle = rgba(color, alpha);
        ctx.beginPath();
        ctx.arc(x, y, radius, 0, TAU);
        ctx.fill();
        if (star.bright > 0.84) {
          ctx.strokeStyle = rgba(color, alpha * 0.5);
          ctx.lineWidth = 0.7;
          const arm = radius * 2.6;
          ctx.beginPath();
          ctx.moveTo(x - arm, y);
          ctx.lineTo(x + arm, y);
          ctx.moveTo(x, y - arm);
          ctx.lineTo(x, y + arm);
          ctx.stroke();
        }
      }
      ctx.restore();
    }

    function drawSun(colors: VaporwavePaletteColors) {
      const breath = 0.5 + 0.5 * Math.sin(time * 1.6);
      const radius = sunRadius * (1 + 0.008 * Math.sin(time * 1.6));
      const cx = sunX + pointerX * 12;
      const cy = sunY + pointerY * 5;

      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      const glow = ctx.createRadialGradient(cx, cy, radius * 0.25, cx, cy, radius * 2.15);
      glow.addColorStop(0, rgba(colors.sunGlow, 0.28 + 0.05 * breath));
      glow.addColorStop(0.45, rgba(colors.sunGlow, 0.11));
      glow.addColorStop(1, rgba(colors.sunGlow, 0));
      ctx.fillStyle = glow;
      ctx.beginPath();
      ctx.arc(cx, cy, radius * 2.15, 0, TAU);
      ctx.fill();
      ctx.restore();

      /* One even-odd path: the circle plus the lower horizontal cuts become holes. */
      const silhouette = new Path2D();
      silhouette.arc(cx, cy, radius, 0, TAU);
      const sliceBreath = 0.86 + 0.28 * breath;
      for (const [topFraction, heightFraction] of SUN_SLICES) {
        const top = cy - radius + topFraction * radius * 2;
        const height = Math.max(1, heightFraction * radius * 2 * sliceBreath);
        silhouette.rect(cx - radius - 1, top, radius * 2 + 2, height);
      }
      ctx.save();
      ctx.clip(silhouette, "evenodd");
      const sunGradient = ctx.createLinearGradient(cx, cy - radius, cx, cy + radius);
      sunGradient.addColorStop(0, colors.sunTop);
      sunGradient.addColorStop(0.45, colors.sunMid);
      sunGradient.addColorStop(0.82, colors.sunBottom);
      sunGradient.addColorStop(1, colors.sunBottom);
      ctx.fillStyle = sunGradient;
      ctx.fillRect(cx - radius - 1, cy - radius - 1, radius * 2 + 2, radius * 2 + 2);
      ctx.restore();

      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      ctx.strokeStyle = rgba(colors.sunTop, 0.28);
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(cx, cy, radius, 0, TAU);
      ctx.stroke();
      ctx.restore();
    }

    function drawRidge(
      points: RidgePoint[],
      heightScale: number,
      fill: string,
      rim: string,
      parallax: number,
    ) {
      const shift = pointerX * parallax;
      const yOffset = pointerY * 2;
      const left = -24 + shift;
      const right = widthCss + 24 + shift;
      ctx.beginPath();
      ctx.moveTo(left, horizonY + 1);
      for (const point of points) {
        const x = left + point.x * (right - left);
        const y = horizonY - point.h * heightScale + yOffset;
        ctx.lineTo(x, Math.min(horizonY, y));
      }
      ctx.lineTo(right, horizonY + 1);
      ctx.closePath();
      ctx.fillStyle = fill;
      ctx.fill();

      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      ctx.beginPath();
      for (const [index, point] of points.entries()) {
        const x = left + point.x * (right - left);
        const y = horizonY - point.h * heightScale + yOffset;
        if (index === 0) ctx.moveTo(x, Math.min(horizonY, y));
        else ctx.lineTo(x, Math.min(horizonY, y));
      }
      ctx.strokeStyle = rgba(rim, 0.14);
      ctx.lineWidth = 4;
      ctx.stroke();
      ctx.strokeStyle = rgba(rim, 0.42);
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.restore();
    }

    function drawMountains(colors: VaporwavePaletteColors) {
      drawRidge(ridgeFar, heightCss * 0.15, colors.mountainsFar, colors.mountainRim, 6);
      drawRidge(ridgeNear, heightCss * 0.105, colors.mountainsNear, colors.mountainRim, 11);
    }

    function drawFloor(colors: VaporwavePaletteColors) {
      const floorHeight = heightCss - horizonY;
      const floor = ctx.createLinearGradient(0, horizonY, 0, heightCss);
      floor.addColorStop(0, colors.floorTop);
      floor.addColorStop(1, colors.floorBottom);
      ctx.fillStyle = floor;
      ctx.fillRect(0, horizonY, widthCss, floorHeight);

      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      const glowRadius = Math.min(stageWidthCss * 0.62, heightCss * 0.5);
      const horizonGlow = ctx.createRadialGradient(
        sunX + pointerX * 8,
        horizonY,
        0,
        sunX + pointerX * 8,
        horizonY,
        glowRadius,
      );
      horizonGlow.addColorStop(0, rgba(colors.horizonGlow, 0.26));
      horizonGlow.addColorStop(0.42, rgba(colors.horizonGlow, 0.1));
      horizonGlow.addColorStop(1, rgba(colors.horizonGlow, 0));
      ctx.fillStyle = horizonGlow;
      ctx.fillRect(
        0,
        Math.max(0, horizonY - glowRadius * 0.55),
        widthCss,
        Math.min(heightCss, horizonY + floorHeight) - Math.max(0, horizonY - glowRadius * 0.55),
      );
      ctx.restore();
    }

    function strokePath(path: Path2D, gradient: CanvasGradient, width: number) {
      ctx.strokeStyle = gradient;
      ctx.lineWidth = width;
      ctx.stroke(path);
    }

    function drawGrid(colors: VaporwavePaletteColors) {
      const floorHeight = heightCss - horizonY;
      const vx = sunX + pointerX * 6;
      const step = Math.max(58, widthCss / 20);

      const primaryCore = ctx.createLinearGradient(0, horizonY, 0, heightCss);
      primaryCore.addColorStop(0, rgba(colors.gridPrimary, 0));
      primaryCore.addColorStop(0.16, rgba(colors.gridPrimary, 0.25));
      primaryCore.addColorStop(1, rgba(colors.gridPrimary, 0.82));

      const secondaryCore = ctx.createLinearGradient(0, horizonY, 0, heightCss);
      secondaryCore.addColorStop(0, rgba(colors.gridSecondary, 0));
      secondaryCore.addColorStop(0.16, rgba(colors.gridSecondary, 0.32));
      secondaryCore.addColorStop(1, rgba(colors.gridSecondary, 0.94));

      ctx.save();
      ctx.beginPath();
      ctx.rect(0, horizonY + 0.5, widthCss, floorHeight - 0.5);
      ctx.clip();

      const primaryPath = new Path2D();
      const secondaryPath = new Path2D();
      const columns = Math.ceil(Math.max(vx, widthCss - vx) / step) + 1;
      for (let index = -columns; index <= columns; index += 1) {
        const bottomX = vx + index * step;
        if (bottomX < -step || bottomX > widthCss + step) continue;
        const path = Math.abs(index) % 6 === 0 ? secondaryPath : primaryPath;
        path.moveTo(vx, horizonY);
        path.lineTo(bottomX, heightCss + 2);
      }

      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      ctx.strokeStyle = rgba(colors.gridPrimary, 0.1);
      ctx.lineWidth = 6;
      ctx.stroke(primaryPath);
      ctx.strokeStyle = rgba(colors.gridSecondary, 0.14);
      ctx.lineWidth = 7;
      ctx.stroke(secondaryPath);
      ctx.restore();
      strokePath(primaryPath, primaryCore, 1.15);
      strokePath(secondaryPath, secondaryCore, 1.45);

      for (let index = 0; index < GRID_ROWS; index += 1) {
        const wrapped = (((index + phase) % GRID_ROWS) + GRID_ROWS) % GRID_ROWS;
        const u = wrapped / GRID_ROWS;
        if (u <= 0.002) continue;
        const y = horizonY + floorHeight * Math.pow(u, 2.35);
        const alpha = 0.1 + 0.72 * u;
        const color = index % 4 === 0 ? colors.gridSecondary : colors.gridPrimary;
        ctx.save();
        ctx.globalCompositeOperation = "lighter";
        ctx.strokeStyle = rgba(color, alpha * 0.22);
        ctx.lineWidth = 4.5;
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(widthCss, y);
        ctx.stroke();
        ctx.restore();
        ctx.strokeStyle = rgba(color, alpha);
        ctx.lineWidth = 1 + u * 0.45;
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(widthCss, y);
        ctx.stroke();
      }
      ctx.restore();

      ctx.strokeStyle = rgba(colors.horizonGlow, 0.82);
      ctx.lineWidth = 1.3;
      ctx.beginPath();
      ctx.moveTo(0, horizonY);
      ctx.lineTo(widthCss, horizonY);
      ctx.stroke();
      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      ctx.strokeStyle = rgba(colors.horizonGlow, 0.24);
      ctx.lineWidth = 6;
      ctx.beginPath();
      ctx.moveTo(0, horizonY);
      ctx.lineTo(widthCss, horizonY);
      ctx.stroke();
      ctx.restore();
    }

    /**
     * One wireframe palm: two offset trunk edges with curved rungs, and eight neon
     * fronds with swept outlines, a rib and cross-rungs. The crown sways gently.
     */
    function drawPalm(
      baseX: number,
      baseY: number,
      height: number,
      lean: number,
      sway: number,
      colors: VaporwavePaletteColors,
    ) {
      const crownX = baseX + lean;
      const crownY = baseY - height;
      const p0: Point = { x: baseX, y: baseY };
      const p1: Point = { x: baseX + lean * 0.1, y: baseY - height * 0.48 };
      const p2: Point = { x: baseX + lean * 0.58, y: baseY - height * 0.82 };
      const p3: Point = { x: crownX, y: crownY };

      const glowPath = new Path2D();
      const trunkPath = new Path2D();
      const samples = 14;
      const leftEdge: Point[] = [];
      const rightEdge: Point[] = [];
      for (let index = 0; index <= samples; index += 1) {
        const t = index / samples;
        const point = cubicPoint(p0, p1, p2, p3, t);
        const tangent = cubicTangent(p0, p1, p2, p3, t);
        const length = Math.hypot(tangent.x, tangent.y) || 1;
        const nx = -tangent.y / length;
        const ny = tangent.x / length;
        const half = height * 0.026 * (1 - 0.58 * t);
        leftEdge.push({ x: point.x + nx * half, y: point.y + ny * half });
        rightEdge.push({ x: point.x - nx * half, y: point.y - ny * half });
      }
      const edgePath = (edge: Point[], target: Path2D) => {
        target.moveTo(edge[0].x, edge[0].y);
        for (let index = 1; index < edge.length; index += 1) {
          target.lineTo(edge[index].x, edge[index].y);
        }
      };
      edgePath(leftEdge, trunkPath);
      edgePath(rightEdge, trunkPath);
      edgePath(leftEdge, glowPath);
      edgePath(rightEdge, glowPath);
      for (let index = 2; index < samples; index += 2) {
        trunkPath.moveTo(leftEdge[index].x, leftEdge[index].y);
        trunkPath.lineTo(rightEdge[index].x, rightEdge[index].y);
        glowPath.moveTo(leftEdge[index].x, leftEdge[index].y);
        glowPath.lineTo(rightEdge[index].x, rightEdge[index].y);
      }

      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      ctx.strokeStyle = rgba(colors.palmAccent, 0.16);
      ctx.lineWidth = 5;
      ctx.lineCap = "round";
      ctx.stroke(glowPath);
      ctx.restore();
      ctx.save();
      ctx.lineCap = "round";
      ctx.strokeStyle = rgba(colors.palm, 0.72);
      ctx.lineWidth = 1.15;
      ctx.stroke(trunkPath);
      ctx.restore();

      ctx.save();
      ctx.translate(crownX, crownY);
      ctx.rotate(sway);
      const frondCount = 8;
      for (let index = 0; index < frondCount; index += 1) {
        const spread = (index / (frondCount - 1)) * 2 - 1;
        const angle =
          -Math.PI * 0.5 + spread * 1.25 + Math.sin(time * 0.85 + index * 0.9) * 0.025;
        const length = height * (0.34 + 0.12 * Math.sin(index * 2.13 + 0.8));
        const f0: Point = { x: 0, y: 0 };
        const f1: Point = {
          x: Math.cos(angle) * length * 0.48,
          y: Math.sin(angle) * length * 0.82,
        };
        const f2: Point = {
          x: spread * length * 0.92,
          y: -length * (0.46 - 0.15 * Math.abs(spread)) + Math.sin(angle) * length * 0.1,
        };
        const f3: Point = {
          x: spread * length * 1.08,
          y: length * (0.11 + 0.24 * Math.abs(spread)),
        };

        const ribSamples = 10;
        const upper: Point[] = [];
        const lower: Point[] = [];
        const centers: Point[] = [];
        for (let sample = 0; sample <= ribSamples; sample += 1) {
          const t = sample / ribSamples;
          const center = cubicPoint(f0, f1, f2, f3, t);
          const tangent = cubicTangent(f0, f1, f2, f3, t);
          const tangentLength = Math.hypot(tangent.x, tangent.y) || 1;
          const nx = -tangent.y / tangentLength;
          const ny = tangent.x / tangentLength;
          const half = length * 0.115 * Math.sin(Math.PI * Math.pow(t, 0.78)) * (1 - 0.25 * t);
          centers.push(center);
          upper.push({ x: center.x + nx * half, y: center.y + ny * half });
          lower.push({ x: center.x - nx * half, y: center.y - ny * half });
        }
        const leaf = new Path2D();
        leaf.moveTo(upper[0].x, upper[0].y);
        for (let sample = 1; sample < upper.length; sample += 1) {
          leaf.lineTo(upper[sample].x, upper[sample].y);
        }
        for (let sample = lower.length - 1; sample >= 0; sample -= 1) {
          leaf.lineTo(lower[sample].x, lower[sample].y);
        }
        leaf.closePath();

        const rib = new Path2D();
        rib.moveTo(centers[0].x, centers[0].y);
        for (let sample = 1; sample < centers.length; sample += 1) {
          rib.lineTo(centers[sample].x, centers[sample].y);
        }

        ctx.save();
        ctx.lineCap = "round";
        ctx.lineJoin = "round";
        ctx.globalCompositeOperation = "lighter";
        ctx.strokeStyle = rgba(colors.palm, 0.13);
        ctx.lineWidth = 4.5;
        ctx.stroke(leaf);
        ctx.restore();
        ctx.strokeStyle = rgba(colors.palm, 0.72);
        ctx.lineWidth = 1.1;
        ctx.stroke(leaf);
        ctx.strokeStyle = rgba(colors.palmAccent, 0.52);
        ctx.lineWidth = 0.85;
        ctx.stroke(rib);
        ctx.beginPath();
        for (let sample = 2; sample <= ribSamples - 2; sample += 2) {
          ctx.moveTo(upper[sample].x, upper[sample].y);
          ctx.lineTo(lower[sample].x, lower[sample].y);
        }
        ctx.strokeStyle = rgba(colors.palmAccent, 0.34);
        ctx.lineWidth = 0.8;
        ctx.stroke();
      }
      ctx.restore();
    }

    function drawPalms(colors: VaporwavePaletteColors) {
      const baseY = heightCss + palmHeight * 0.03;
      const leftX = stageLeftCss + stageWidthCss * 0.085;
      const rightX = stageLeftCss + stageWidthCss * 0.915;
      const swayLeft = Math.sin(time * 0.72 + 0.4) * 0.03;
      const swayRight = Math.sin(time * 0.66 + 2.2) * 0.03;
      drawPalm(leftX, baseY, palmHeight, palmHeight * 0.12, swayLeft, colors);
      drawPalm(rightX, baseY, palmHeight * 0.9, -palmHeight * 0.1, swayRight, colors);
    }

    function drawScene() {
      const colors =
        VAPORWAVE_PALETTES[props.palette] ?? VAPORWAVE_PALETTES["magenta-sunset"];
      drawSky(colors);
      drawStars(colors);
      drawSun(colors);
      drawMountains(colors);
      drawFloor(colors);
      drawGrid(colors);
      drawPalms(colors);
    }

    function draw() {
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, widthCss, heightCss);
      drawScene();
    }

    function animate(now: number) {
      frame = requestAnimationFrame(animate);
      if (disposed) return;
      const raw = Math.min(0.1, Math.max(0, (now - lastTime) / 1000));
      lastTime = now;
      if (reduceMotion) {
        const key = `${props.palette}|${layoutVersion}`;
        if (key !== lastStaticKey) {
          lastStaticKey = key;
          draw();
        }
        return;
      }
      const bpm = clampVaporwaveBpm(props.bpm);
      const speed = Math.max(0.05, props.speed || 1);
      const motion = (bpm / VAPORWAVE_DEFAULT_BPM) * speed;
      time += raw * motion;
      phase = (phase + raw * motion * GRID_RATE) % GRID_ROWS;
      const ease = 1 - Math.exp(-raw * 4);
      pointerX += (targetX - pointerX) * ease;
      pointerY += (targetY - pointerY) * ease;
      draw();
    }

    function onPointerMove(event: PointerEvent) {
      if (reduceMotion) return;
      targetX = Math.max(-1, Math.min(1, (event.clientX / Math.max(1, window.innerWidth)) * 2 - 1));
      targetY = Math.max(-1, Math.min(1, (event.clientY / Math.max(1, window.innerHeight)) * 2 - 1));
    }

    function resetPointer() {
      targetX = 0;
      targetY = 0;
    }

    function onMotionPreference() {
      reduceMotion = motionQuery?.matches ?? false;
      lastStaticKey = "";
    }

    onCleanup(() => {
      disposed = true;
      cancelAnimationFrame(frame);
      window.removeEventListener("resize", layout);
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("blur", resetPointer);
      motionQuery?.removeEventListener("change", onMotionPreference);
      observer?.disconnect();
    });

    if (typeof window.matchMedia === "function") {
      motionQuery = window.matchMedia("(prefers-reduced-motion: reduce)");
      reduceMotion = motionQuery.matches;
      motionQuery.addEventListener("change", onMotionPreference);
    }
    window.addEventListener("resize", layout);
    window.addEventListener("pointermove", onPointerMove, { passive: true });
    window.addEventListener("blur", resetPointer);
    if (typeof ResizeObserver !== "undefined") {
      observer = new ResizeObserver(() => layout());
      observer.observe(wrap);
      const main = mainPane();
      if (main) observer.observe(main);
    }
    layout();
    lastTime = performance.now();
    frame = requestAnimationFrame(animate);
  });

  return (
    <div
      class="vaporwave-backdrop"
      ref={wrap}
      data-vaporwave-palette={props.palette}
      data-vaporwave-scanlines={props.scanlines ? "on" : "off"}
      aria-hidden="true"
    >
      <canvas class="vaporwave-canvas" ref={canvas} />
      <div class="vaporwave-scanlines" />
      <div class="vaporwave-vignette" />
    </div>
  );
}
