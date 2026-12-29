/**
 * T-Rex Runner theme backdrop.
 *
 * Based on chirag64/t-rex-runner-bot and Chrome's offline dinosaur game, using
 * the original 1x sprite sheets (the cacti are recoloured green). The runner
 * plays itself, yields to W / Up / Space for manual jumps, and returns to
 * autopilot after a few idle seconds. A crash restarts on its own after a
 * short delay, or immediately when a jump key is pressed.
 *
 * Rendering is pixel-perfect: the canvas is addressed in device pixels and
 * every art pixel is drawn at an integer number of device pixels. Physics and
 * speed constants follow the reference runner (6 px/frame, gravity 0.6 px/frame²,
 * jump velocity 10 px/frame, drop velocity 5 px/frame), scaled to the stage.
 */

import { onCleanup, onMount } from "solid-js";
import { themeMotion } from "../lib/theme";
import cloudUrl from "../assets/dino/cloud.png";
import horizonUrl from "../assets/dino/horizon.png";
import largeCactusUrl from "../assets/dino/obstacle-large.png";
import smallCactusUrl from "../assets/dino/obstacle-small.png";
import restartUrl from "../assets/dino/restart.png";
import textUrl from "../assets/dino/text.png";
import trexMaskUrl from "../assets/dino/trex-mask.png";
import trexUrl from "../assets/dino/trex.png";

const JUMP_CODES = new Set(["Space", "ArrowUp", "KeyW"]);
const MANUAL_HOLD_MS = 5000;
const RESTART_DELAY_MS = 3000;
const STEP_SECONDS = 1 / 120;
const FPS = 60;

/* Reference game behaviour, in art pixels and frames. */
const REFERENCE_WIDTH_ART = 600;
const REF_CLEAR_TIME = 3; // seconds before the first obstacle appears
const REF_SPEED_FRAMES = 6;
const REF_MAX_SPEED_FRAMES = 12;
const REF_ACCELERATION_FRAMES = 0.001;
const REF_GRAVITY_FRAMES = 0.6;
const REF_JUMP_VELOCITY_FRAMES = 10;
const REF_DROP_VELOCITY_FRAMES = 5;
const REF_MIN_JUMP_HEIGHT_ART = 30;
const REF_MAX_JUMP_HEIGHT_ART = 63;
const REF_GAP_COEFFICIENT = 0.6;
const REF_MAX_GAP_COEFFICIENT = 1.5;

/* Art-pixel units per second / second squared. */
const GRAVITY_ART = REF_GRAVITY_FRAMES * FPS * FPS;
const JUMP_VELOCITY_ART = REF_JUMP_VELOCITY_FRAMES * FPS;
const DROP_VELOCITY_ART = REF_DROP_VELOCITY_FRAMES * FPS;

/* Sprite-sheet frames in art pixels. */
const DINO_W = 44;
const DINO_H = 47;
const DINO_START_X_ART = 50;
const DINO_JUMP_FRAME_X = 0;
const DINO_RUN_FRAMES_X = [88, 132] as const;
const DINO_CRASH_FRAME_X = 220;
/* Reference geometry: horizon top is 127, sprite frame bottom is 140, viewport
   height is 150. Sprite frames therefore end 13 art px below the horizon top. */
const FRAME_BOTTOM_ART = 13;

type ObstacleKind = "cactus-small" | "cactus-large";
type RunnerMode = "auto" | "manual" | "over";

interface Obstacle {
  kind: ObstacleKind;
  size: 1 | 2 | 3;
  /** Stage-local x position in art pixels. */
  x: number;
  /** Gap after this obstacle in art pixels. */
  gap: number;
}

interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

interface CactusConfig {
  width: number;
  height: number;
  multipleSpeed: number;
  minGap: number;
  boxes: [Box, Box, Box];
}

/* Obstacle.types from the reference runner, in art pixels. */
const SMALL_CACTUS: CactusConfig = {
  width: 17,
  height: 35,
  multipleSpeed: 3,
  minGap: 120,
  boxes: [
    { x: 0, y: 7, w: 5, h: 27 },
    { x: 4, y: 0, w: 6, h: 34 },
    { x: 10, y: 4, w: 7, h: 14 },
  ],
};

const LARGE_CACTUS: CactusConfig = {
  width: 25,
  height: 50,
  multipleSpeed: 6,
  minGap: 120,
  boxes: [
    { x: 0, y: 12, w: 7, h: 38 },
    { x: 8, y: 0, w: 7, h: 49 },
    { x: 13, y: 10, w: 10, h: 38 },
  ],
};

/**
 * Trex.collisionBoxes from the reference runner, adjusted by its tRexBox
 * origin (xPos + 1, yPos + 1). Coordinates are relative to the sprite frame.
 */
const DINO_BOXES: Box[] = [
  { x: 2, y: 0, w: 30, h: 26 },
  { x: 33, y: 1, w: 8, h: 16 },
  { x: 11, y: 36, w: 14, h: 8 },
  { x: 2, y: 25, w: 29, h: 5 },
  { x: 6, y: 31, w: 21, h: 4 },
  { x: 10, y: 35, w: 15, h: 4 },
];

interface Sprites {
  trex: HTMLImageElement;
  trexMask: HTMLImageElement;
  text: HTMLImageElement;
  smallCactus: HTMLImageElement;
  largeCactus: HTMLImageElement;
  cloud: HTMLImageElement;
  horizon: HTMLImageElement;
  restart: HTMLImageElement;
}

function loadImage(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error(`could not load ${url}`));
    image.src = url;
  });
}

function isInteractiveElement(element: Element | null): boolean {
  if (!(element instanceof HTMLElement)) return false;
  if (element.isContentEditable) return true;
  return Boolean(
    element.closest(
      "input, textarea, select, button, a, [contenteditable='true'], [role='textbox'], [role='button'], .xterm",
    ),
  );
}

function overlaps(a: Box, b: Box): boolean {
  return a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
}

/* -------------------------------------------------------------------------- */
/* Component                                                                  */
/* -------------------------------------------------------------------------- */

export function DinoRunner() {
  let wrap!: HTMLDivElement;
  let canvas!: HTMLCanvasElement;

  onMount(() => {
    const context = canvas.getContext("2d");
    if (!context) return;
    const ctx: CanvasRenderingContext2D = context;

    let disposed = false;
    let sprites: Sprites | null = null;
    let frame = 0;
    let observer: ResizeObserver | null = null;

    /* Rendering scale: integer device pixels per art pixel, for crisp art. */
    let dpr = 1;
    let pixelScale = 2;
    let artCss = 2;

    /* Layout in CSS pixels; physics in art pixels. */
    let widthCss = 0;
    let heightCss = 0;
    let horizonTopCss = 0;
    let stageLeftCss = 0;
    let stageWidthCss = 0;
    let stageWidthArt = 0;
    let viewportFactor = 1;
    let baseSpeedArt = 0;
    let maxSpeedArt = 0;
    let accelerationArt = 0;

    /* Game state. */
    let mode: RunnerMode = "auto";
    let gameOver = false;
    let restartAt = 0;
    let manualUntil = 0;
    let jumping = false;
    let jumpHeightArt = 0;
    let climbSpeedArt = 0;
    let reachedMinHeight = false;
    let speedArt = 0;
    let distanceArt = 0;
    let score = 0;
    let deaths = 0;
    let horizonOffsetArt = 0;
    let runTime = 0;
    let runPhase = 0;
    let obstacles: Obstacle[] = [];
    let lastTime = performance.now();
    let accumulator = 0;
    let lastScoreShown = -1;

    const heldJumpKeys = new Set<string>();
    const clouds = Array.from({ length: 7 }, (_, index) => ({
      x: (0.06 + index * 0.157) % 1,
      y: 0.08 + ((index * 29) % 40) / 100,
    }));

    function mainPane(): HTMLElement | null {
      const shell = wrap.closest(".shell");
      return shell ? shell.querySelector<HTMLElement>(".main") : null;
    }

    function layout() {
      const rect = wrap.getBoundingClientRect();
      const nextDpr = window.devicePixelRatio || 1;
      // Integer device pixels per art pixel (~2x CSS at any DPI, including 4K at 150%).
      const nextPixelScale = Math.max(1, Math.round(2 * nextDpr));

      // Snap the CSS box to a 4px grid. At 100%, 125%, 150%, 175% and 200%
      // Windows display scaling a 4px CSS span is a whole number of device
      // pixels, so the backing store maps 1:1 to the screen. A fractional CSS
      // box (for example 2560/1.5 = 1706.666px on a 4K screen at 150%) otherwise
      // makes the compositor resample the entire canvas and soften the art.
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
      pixelScale = nextPixelScale;
      artCss = nextPixelScale / nextDpr;
      widthCss = nextWidthCss;
      heightCss = nextHeightCss;

      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.imageSmoothingEnabled = false;

      /* Ground line at row 4 of the 12 px horizon sprite; sprites sit inside
         the ground band below it, as in the reference. */
      const groundLineCss = heightCss - 39 * artCss;
      horizonTopCss = groundLineCss - 4 * artCss;

      const main = mainPane();
      const mainRect = main?.getBoundingClientRect();
      stageLeftCss = mainRect ? Math.max(0, Math.min(widthCss, mainRect.left)) : 0;
      const stageRightCss = mainRect
        ? Math.max(stageLeftCss, Math.min(widthCss, mainRect.right))
        : widthCss;
      stageWidthCss = stageRightCss - stageLeftCss;
      if (stageWidthCss < 260) {
        stageLeftCss = 0;
        stageWidthCss = widthCss;
      }
      stageWidthArt = stageWidthCss / artCss;

      /* Match the reference viewport's travel time without letting a very wide
         window accelerate past the reference's 360 art px/s. */
      viewportFactor = Math.min(1, stageWidthArt / REFERENCE_WIDTH_ART);
      baseSpeedArt = REF_SPEED_FRAMES * FPS * viewportFactor;
      maxSpeedArt = REF_MAX_SPEED_FRAMES * FPS * viewportFactor;
      accelerationArt = REF_ACCELERATION_FRAMES * FPS * FPS * viewportFactor;
    }

    function dinoXArt(): number {
      return Math.min(DINO_START_X_ART, stageWidthArt * 0.12);
    }

    function setMode(next: RunnerMode) {
      if (mode === next) return;
      mode = next;
      wrap.dataset.dinoMode = next;
    }

    function syncMode(now: number) {
      setMode(gameOver ? "over" : now < manualUntil ? "manual" : "auto");
    }

    function startJump() {
      if (gameOver || jumping) return;
      jumping = true;
      climbSpeedArt = JUMP_VELOCITY_ART;
      reachedMinHeight = false;
    }

    function endJump() {
      if (!jumping || !reachedMinHeight) return;
      if (climbSpeedArt > DROP_VELOCITY_ART) climbSpeedArt = DROP_VELOCITY_ART;
    }

    function cactusConfig(kind: ObstacleKind): CactusConfig {
      return kind === "cactus-large" ? LARGE_CACTUS : SMALL_CACTUS;
    }

    function obstacleWidthArt(obstacle: Obstacle): number {
      return cactusConfig(obstacle.kind).width * obstacle.size;
    }

    function speedFramesArt(): number {
      return speedArt / FPS;
    }

    function obstacleGapArt(config: CactusConfig, size: 1 | 2 | 3): number {
      const width = config.width * size;
      const minGap = Math.round(
        width * speedFramesArt() + config.minGap * REF_GAP_COEFFICIENT,
      );
      const maxGap = Math.round(minGap * REF_MAX_GAP_COEFFICIENT);
      return minGap + Math.random() * (maxGap - minGap);
    }

    function makeObstacle(): Obstacle {
      const large = Math.random() < 0.42;
      const kind: ObstacleKind = large ? "cactus-large" : "cactus-small";
      const config = cactusConfig(kind);
      const maxSize = speedFramesArt() >= config.multipleSpeed ? 3 : 1;
      const size = (1 + Math.floor(Math.random() * maxSize)) as 1 | 2 | 3;
      return {
        kind,
        size,
        x: stageWidthArt - config.width * size,
        gap: obstacleGapArt(config, size),
      };
    }

    function spawnObstacles() {
      if (runTime < REF_CLEAR_TIME) return;
      const last = obstacles[obstacles.length - 1];
      if (!last) {
        obstacles.push(makeObstacle());
        return;
      }
      const minX = last.x + obstacleWidthArt(last) + last.gap;
      if (minX < stageWidthArt) {
        const next = makeObstacle();
        // Keep at least the previous obstacle's gap even when the new cluster is
        // wider than the spare room at the right edge.
        next.x = Math.max(next.x, minX);
        obstacles.push(next);
      }
    }

    function resetGame(manual: boolean, jump: boolean) {
      gameOver = false;
      restartAt = 0;
      jumping = false;
      jumpHeightArt = 0;
      climbSpeedArt = 0;
      reachedMinHeight = false;
      speedArt = baseSpeedArt;
      distanceArt = 0;
      score = 0;
      horizonOffsetArt = 0;
      runTime = 0;
      runPhase = 0;
      obstacles = [];
      manualUntil = manual ? performance.now() + MANUAL_HOLD_MS : 0;
      accumulator = 0;
      lastScoreShown = -1;
      heldJumpKeys.clear();
      wrap.dataset.dinoScore = "0";
      if (jump) startJump();
      syncMode(performance.now());
    }

    function die(now: number) {
      if (gameOver) return;
      gameOver = true;
      manualUntil = 0;
      restartAt = now + RESTART_DELAY_MS;
      jumping = false;
      jumpHeightArt = 0;
      climbSpeedArt = 0;
      reachedMinHeight = false;
      heldJumpKeys.clear();
      deaths += 1;
      wrap.dataset.dinoDeaths = String(deaths);
      setMode("over");
    }

    function dinoTopArt(): number {
      return FRAME_BOTTOM_ART - DINO_H - jumpHeightArt;
    }

    function dinoCollisionBoxes(): Box[] {
      const x = dinoXArt();
      const y = dinoTopArt();
      return DINO_BOXES.map((box) => ({ x: x + box.x, y: y + box.y, w: box.w, h: box.h }));
    }

    function obstacleCollisionBoxes(obstacle: Obstacle): Box[] {
      const config = cactusConfig(obstacle.kind);
      const totalWidth = config.width * obstacle.size;
      const [left, middle, right] = config.boxes.map((box) => ({ ...box }));
      if (obstacle.size > 1) {
        middle.w = totalWidth - left.w - right.w;
        right.x = totalWidth - right.w;
      }
      const outerX = obstacle.x + 1;
      const outerY = FRAME_BOTTOM_ART - config.height + 1;
      return [left, middle, right].map((box) => ({
        x: outerX + box.x,
        y: outerY + box.y,
        w: box.w,
        h: box.h,
      }));
    }

    function collides(): boolean {
      const dinoBoxes = dinoCollisionBoxes();
      const dinoX = dinoXArt();
      for (const obstacle of obstacles) {
        const width = obstacleWidthArt(obstacle);
        if (obstacle.x > dinoX + DINO_W || obstacle.x + width < dinoX) continue;
        const boxes = obstacleCollisionBoxes(obstacle);
        for (const dinoBox of dinoBoxes) {
          for (const box of boxes) {
            if (overlaps(dinoBox, box)) return true;
          }
        }
      }
      return false;
    }

    function update(dt: number) {
      if (gameOver) return;
      const now = performance.now();
      speedArt = Math.min(maxSpeedArt, speedArt + accelerationArt * dt);
      const travelArt = speedArt * dt;
      distanceArt += travelArt;
      score = Math.floor(distanceArt * 0.025);
      horizonOffsetArt = (horizonOffsetArt + travelArt) % 1200;
      runTime += dt;

      const cloudStep = (travelArt * artCss * 0.2) / Math.max(widthCss, 1);
      for (const cloud of clouds) {
        cloud.x -= cloudStep;
        if (cloud.x < -0.12) cloud.x = 1.08;
      }

      if (jumping) {
        jumpHeightArt += climbSpeedArt * dt;
        climbSpeedArt -= GRAVITY_ART * dt;
        if (jumpHeightArt >= REF_MIN_JUMP_HEIGHT_ART) reachedMinHeight = true;
        if (
          jumpHeightArt > REF_MAX_JUMP_HEIGHT_ART &&
          climbSpeedArt > DROP_VELOCITY_ART
        ) {
          climbSpeedArt = DROP_VELOCITY_ART;
        }
        if (jumpHeightArt <= 0) {
          jumpHeightArt = 0;
          climbSpeedArt = 0;
          jumping = false;
          reachedMinHeight = false;
        }
      } else {
        runPhase += dt;
      }

      for (const obstacle of obstacles) obstacle.x -= travelArt;
      // Obstacles are stage-relative, but the canvas covers the whole shell. Keep one
      // until its trailing edge has left the canvas itself (plus a small fully-offscreen
      // margin), so it glides behind the sidebar instead of popping out on screen.
      const cullRightEdgeArt = -(stageLeftCss + 24) / Math.max(0.0001, artCss);
      obstacles = obstacles.filter(
        (obstacle) => obstacle.x + obstacleWidthArt(obstacle) > cullRightEdgeArt,
      );

      if (runTime >= REF_CLEAR_TIME) spawnObstacles();

      if (now >= manualUntil && !jumping) {
        const dinoX = dinoXArt();
        const dinoRight = dinoX + DINO_W;
        const next = obstacles.find((obstacle) => {
          return obstacle.x + obstacleWidthArt(obstacle) > dinoX;
        });
        if (next) {
          const lead = speedArt * 0.1;
          if (next.x <= dinoRight + lead && next.x + obstacleWidthArt(next) > dinoX) {
            startJump();
          }
        }
      }

      if (collides()) die(now);
    }

    /* ---------------------------------------------------------------------- */
    /* Drawing: every destination is snapped to device pixels and every art    */
    /* pixel lands on an integer multiple of pixelScale.                       */
    /* ---------------------------------------------------------------------- */

    function drawArt(
      image: HTMLImageElement,
      sourceX: number,
      sourceY: number,
      sourceW: number,
      sourceH: number,
      cssX: number,
      cssY: number,
    ) {
      ctx.drawImage(
        image,
        sourceX,
        sourceY,
        sourceW,
        sourceH,
        Math.round(cssX * dpr),
        Math.round(cssY * dpr),
        sourceW * pixelScale,
        sourceH * pixelScale,
      );
    }

    function dinoFrameSourceX(): number {
      if (gameOver) return DINO_CRASH_FRAME_X;
      if (jumping) return DINO_JUMP_FRAME_X;
      return DINO_RUN_FRAMES_X[Math.floor(runPhase * 12) % 2];
    }

    function dinoCssBox() {
      return {
        x: stageLeftCss + dinoXArt() * artCss,
        y: horizonTopCss + dinoTopArt() * artCss,
      };
    }

    function drawClouds() {
      if (!sprites) return;
      for (const cloud of clouds) {
        drawArt(
          sprites.cloud,
          0,
          0,
          46,
          14,
          cloud.x * widthCss,
          cloud.y * heightCss,
        );
      }
    }

    function drawHorizon() {
      if (!sprites) return;
      const tileCss = 1200 * artCss;
      const offsetCss = (horizonOffsetArt % 1200) * artCss;
      for (let x = -offsetCss; x < widthCss; x += tileCss) {
        drawArt(sprites.horizon, 0, 0, 1200, 12, x, horizonTopCss);
      }
    }

    function clearGroundAroundDino() {
      if (!sprites) return;
      const sourceX = dinoFrameSourceX();
      const box = dinoCssBox();
      ctx.globalCompositeOperation = "destination-out";
      drawArt(sprites.trexMask, sourceX, 0, DINO_W, DINO_H, box.x, box.y);
      ctx.globalCompositeOperation = "source-over";
    }

    function drawObstacles() {
      if (!sprites) return;
      for (const obstacle of obstacles) {
        const config = cactusConfig(obstacle.kind);
        const sourceWidth = config.width * obstacle.size;
        const sourceX = sourceWidth * (0.5 * (obstacle.size - 1));
        drawArt(
          obstacle.kind === "cactus-large" ? sprites.largeCactus : sprites.smallCactus,
          sourceX,
          0,
          sourceWidth,
          config.height,
          stageLeftCss + obstacle.x * artCss,
          horizonTopCss + (FRAME_BOTTOM_ART - config.height) * artCss,
        );
      }
    }

    function drawDino() {
      if (!sprites) return;
      const sourceX = dinoFrameSourceX();
      const box = dinoCssBox();
      drawArt(sprites.trex, sourceX, 0, DINO_W, DINO_H, box.x, box.y);
    }

    function drawScore() {
      if (!sprites) return;
      const digits = String(Math.min(99999, score)).padStart(5, "0");
      const startX = stageWidthArt - 66;
      const y = horizonTopCss - 82 * artCss;
      for (let index = 0; index < digits.length; index += 1) {
        const value = digits.charCodeAt(index) - 48;
        drawArt(
          sprites.text,
          value * 10,
          0,
          10,
          13,
          stageLeftCss + (startX + index * 11) * artCss,
          y,
        );
      }
    }

    function drawGameOver(now: number) {
      if (!sprites) return;
      const centerX = stageLeftCss + stageWidthCss / 2;
      const textY = Math.max(90, horizonTopCss - 150 * artCss);
      drawArt(sprites.text, 0, 13, 191, 11, centerX - 95.5 * artCss, textY);
      const restartY = textY + 20 * artCss;
      drawArt(sprites.restart, 0, 0, 36, 32, centerX - 18 * artCss, restartY);

      const remaining = Math.max(0, restartAt - now);
      const progress = Math.max(0, Math.min(1, 1 - remaining / RESTART_DELAY_MS));
      const barWidth = Math.round(60 * artCss * dpr);
      const barHeight = Math.max(2, Math.round(3 * artCss * dpr));
      const barX = Math.round((centerX - 30 * artCss) * dpr);
      const y = Math.round((restartY + 37 * artCss) * dpr);
      ctx.fillStyle = "rgba(83, 83, 83, 0.22)";
      ctx.fillRect(barX, y, barWidth, barHeight);
      ctx.fillStyle = "#3f7450";
      ctx.fillRect(barX, y, Math.round(barWidth * progress), barHeight);
    }

    function draw(now: number) {
      ctx.imageSmoothingEnabled = false;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      drawClouds();
      drawHorizon();
      clearGroundAroundDino();
      drawObstacles();
      drawDino();
      drawScore();
      if (gameOver) drawGameOver(now);
    }

    function syncScoreAttribute() {
      if (lastScoreShown === score) return;
      lastScoreShown = score;
      wrap.dataset.dinoScore = String(score);
    }

    function animate(now: number) {
      frame = requestAnimationFrame(animate);
      const raw = Math.min(0.1, Math.max(0, (now - lastTime) / 1000));
      lastTime = now;

      if (gameOver) {
        if (now >= restartAt) resetGame(false, false);
      } else {
        const speedScale = themeMotion().speed;
        accumulator += raw * speedScale;
        let steps = 0;
        while (accumulator >= STEP_SECONDS && !gameOver && steps < 16) {
          update(STEP_SECONDS);
          accumulator -= STEP_SECONDS;
          steps += 1;
        }
        if (steps === 16) accumulator = 0;
      }

      syncMode(now);
      syncScoreAttribute();
      draw(now);
    }

    function handleJump(now: number) {
      if (gameOver) {
        resetGame(true, true);
        return;
      }
      manualUntil = now + MANUAL_HOLD_MS;
      syncMode(now);
      if (!jumping) startJump();
    }

    function onKeyDown(event: KeyboardEvent) {
      if (!sprites) return;
      if (!JUMP_CODES.has(event.code)) return;
      if (event.altKey || event.ctrlKey || event.metaKey || event.isComposing) return;
      if (isInteractiveElement(event.target instanceof Element ? event.target : null)) return;
      if (isInteractiveElement(document.activeElement)) return;
      if (document.querySelector(".scrim, .presentation-layer, .folder-drop-layer, .context-menu")) {
        return;
      }
      event.preventDefault();
      const now = performance.now();
      if (event.repeat) {
        if (!gameOver) {
          manualUntil = Math.max(manualUntil, now + MANUAL_HOLD_MS);
          syncMode(now);
        }
        return;
      }
      heldJumpKeys.add(event.code);
      handleJump(now);
    }

    function onKeyUp(event: KeyboardEvent) {
      if (!JUMP_CODES.has(event.code)) return;
      if (!heldJumpKeys.delete(event.code)) return;
      endJump();
    }

    function onBlur() {
      heldJumpKeys.clear();
      endJump();
    }

    onCleanup(() => {
      disposed = true;
      cancelAnimationFrame(frame);
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("blur", onBlur);
      window.removeEventListener("resize", layout);
      observer?.disconnect();
    });

    void Promise.all([
      loadImage(trexUrl),
      loadImage(trexMaskUrl),
      loadImage(textUrl),
      loadImage(smallCactusUrl),
      loadImage(largeCactusUrl),
      loadImage(cloudUrl),
      loadImage(horizonUrl),
      loadImage(restartUrl),
    ])
      .then(([trex, trexMask, text, smallCactus, largeCactus, cloud, horizon, restart]) => {
        if (disposed) return;
        sprites = { trex, trexMask, text, smallCactus, largeCactus, cloud, horizon, restart };
        layout();
        resetGame(false, false);
        wrap.dataset.dinoMode = "auto";
        wrap.dataset.dinoDeaths = "0";
        wrap.dataset.dinoScore = "0";

        window.addEventListener("keydown", onKeyDown);
        window.addEventListener("keyup", onKeyUp);
        window.addEventListener("blur", onBlur);
        window.addEventListener("resize", layout);
        if (typeof ResizeObserver !== "undefined") {
          observer = new ResizeObserver(() => layout());
          observer.observe(wrap);
          const main = mainPane();
          if (main) observer.observe(main);
        }
        frame = requestAnimationFrame(animate);
      })
      .catch(() => undefined);
  });

  return (
    <div class="dino-backdrop" ref={wrap} aria-hidden="true">
      <canvas class="dino-canvas" ref={canvas} />
    </div>
  );
}
