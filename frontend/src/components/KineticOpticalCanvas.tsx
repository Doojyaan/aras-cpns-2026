import { useEffect, useRef } from "react";

export function KineticOpticalCanvas() {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let width = 0;
    let height = 0;
    let dpr = 1;
    let mouseX = 0.5;
    let mouseY = 0.35;
    let targetX = 0.5;
    let targetY = 0.35;
    let rafId = 0;

    function resize() {
      if (!canvas || !ctx) return;
      dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.floor(width * dpr);
      canvas.height = Math.floor(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    resize();
    window.addEventListener("resize", resize);

    function onPointerMove(e: PointerEvent) {
      targetX = e.clientX / Math.max(width, 1);
      targetY = e.clientY / Math.max(height, 1);
    }

    if (!reducedMotion) {
      window.addEventListener("pointermove", onPointerMove, { passive: true });
    }

    const planes = [
      { cx: 0.16, cy: 0.2, rx: 0.48, ry: 0.42, sx: 0.00045, sy: 0.00036, phase: 0.4, color: "rgba(164, 186, 212, 0.72)" },
      { cx: 0.82, cy: 0.18, rx: 0.46, ry: 0.38, sx: -0.00039, sy: 0.00044, phase: 2.1, color: "rgba(255, 255, 255, 0.96)" },
      { cx: 0.58, cy: 0.7, rx: 0.54, ry: 0.44, sx: 0.00034, sy: -0.0004, phase: 4.0, color: "rgba(154, 178, 204, 0.58)" },
      { cx: 0.22, cy: 0.82, rx: 0.42, ry: 0.36, sx: -0.00032, sy: -0.0003, phase: 5.2, color: "rgba(252, 244, 242, 0.85)" },
      { cx: 0.74, cy: 0.4, rx: 0.32, ry: 0.28, sx: 0.0005, sy: -0.00038, phase: 1.3, color: "rgba(196, 43, 43, 0.09)" },
    ];

    function drawFrame(t: number) {
      if (!ctx) return;
      mouseX += (targetX - mouseX) * 0.04;
      mouseY += (targetY - mouseY) * 0.04;

      const base = ctx.createLinearGradient(0, 0, width, height);
      base.addColorStop(0, "#eef2f6");
      base.addColorStop(0.5, "#e2e8f0");
      base.addColorStop(1, "#eaeff4");
      ctx.fillStyle = base;
      ctx.fillRect(0, 0, width, height);

      for (const p of planes) {
        const driftX = Math.sin(t * p.sx + p.phase) * width * 0.14 + (mouseX - 0.5) * 64;
        const driftY = Math.cos(t * p.sy + p.phase * 1.3) * height * 0.11 + (mouseY - 0.5) * 48;
        const x = p.cx * width + driftX;
        const y = p.cy * height + driftY;
        const r = Math.max(width * p.rx, height * p.ry);

        const grad = ctx.createRadialGradient(x, y, 0, x, y, r);
        grad.addColorStop(0, p.color);
        grad.addColorStop(1, "rgba(226, 232, 240, 0)");
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, width, height);
      }

      ctx.save();
      for (let i = 0; i < 4; i++) {
        const yBase = height * (0.18 + i * 0.22);
        ctx.beginPath();
        ctx.moveTo(0, yBase);
        for (let x = 0; x <= width; x += 48) {
          const wave =
            Math.sin(x * 0.0032 + t * (0.00055 + i * 0.00008) + i * 1.4) * 34 +
            Math.cos(x * 0.0018 - t * 0.00038 + i) * 18;
          ctx.lineTo(x, yBase + wave + (mouseY - 0.5) * 24);
        }
        ctx.strokeStyle = i === 1 ? "rgba(196, 43, 43, 0.10)" : "rgba(255, 255, 255, 0.58)";
        ctx.lineWidth = i === 0 || i === 2 ? 2.2 : 1.4;
        ctx.stroke();
      }
      ctx.restore();

      ctx.save();
      ctx.globalCompositeOperation = "overlay";
      for (let i = 0; i < 3; i++) {
        const offset = Math.sin(t * 0.00032 + i * 2.1) * width * 0.18;
        const x0 = width * (0.18 + i * 0.32) + offset;
        const beam = ctx.createLinearGradient(x0 - 150, 0, x0 + 200, height);
        beam.addColorStop(0, "rgba(255,255,255,0)");
        beam.addColorStop(0.5, "rgba(255,255,255,0.46)");
        beam.addColorStop(1, "rgba(255,255,255,0)");
        ctx.fillStyle = beam;
        ctx.beginPath();
        ctx.moveTo(x0 - 160, 0);
        ctx.lineTo(x0 + 100, 0);
        ctx.lineTo(x0 + 270, height);
        ctx.lineTo(x0 + 10, height);
        ctx.closePath();
        ctx.fill();
      }
      ctx.restore();

      if (!reducedMotion) {
        rafId = requestAnimationFrame(drawFrame);
      }
    }

    drawFrame(1200);

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener("resize", resize);
      window.removeEventListener("pointermove", onPointerMove);
    };
  }, []);

  return (
    <canvas
      ref={canvasRef}
      id="kinetic-bg"
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 block h-screen w-screen"
    />
  );
}
