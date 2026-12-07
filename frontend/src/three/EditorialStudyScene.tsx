import { useEffect, useRef, useState } from "react";
import * as THREE from "three";

interface EditorialStudySceneProps {
  compact?: boolean;
}

/**
 * Lightweight procedural Three.js editorial study centerpiece:
 * Two study notebooks, an architectural grid base, and a minimal brass-and-pine timer ring
 * rendered in the Ruang Siap palette (#F8F7F2, #174C43, #182825).
 * Respects prefers-reduced-motion, pauses when hidden, and falls back gracefully without WebGL.
 */
export default function EditorialStudyScene({
  compact = false,
}: EditorialStudySceneProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [webglUnavailable, setWebglUnavailable] = useState(false);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: true,
        alpha: true,
        powerPreference: "low-power",
      });
    } catch {
      setWebglUnavailable(true);
      return;
    }

    const width = container.clientWidth || 360;
    const height = container.clientHeight || (compact ? 170 : 230);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    renderer.setSize(width, height);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.05;
    container.innerHTML = "";
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();

    const camera = new THREE.PerspectiveCamera(34, width / height, 0.1, 100);
    camera.position.set(0, 3.1, 6.2);
    camera.lookAt(0, 0.25, 0);

    // Warm morning editorial lighting
    const hemiLight = new THREE.HemisphereLight(0xfdfcf7, 0xd8d4c8, 1.15);
    scene.add(hemiLight);

    const keyLight = new THREE.DirectionalLight(0xfff7e6, 1.4);
    keyLight.position.set(4.5, 6.5, 4.0);
    scene.add(keyLight);

    const rimLight = new THREE.DirectionalLight(0x174c43, 0.45);
    rimLight.position.set(-4.0, 2.5, -3.5);
    scene.add(rimLight);

    // Root stage group
    const stage = new THREE.Group();
    scene.add(stage);

    // Subtle architectural grid
    const grid = new THREE.GridHelper(9, 18, 0xbab4a4, 0xd9d5c9);
    grid.position.y = -0.35;
    const gridMaterials = Array.isArray(grid.material)
      ? grid.material
      : [grid.material];
    gridMaterials.forEach((m) => {
      m.transparent = true;
      m.opacity = 0.5;
    });
    stage.add(grid);

    // Materials in Ruang Siap palette
    const pineMat = new THREE.MeshStandardMaterial({
      color: 0x174c43,
      roughness: 0.52,
      metalness: 0.08,
    });
    const inkMat = new THREE.MeshStandardMaterial({
      color: 0x1e3531,
      roughness: 0.6,
      metalness: 0.06,
    });
    const paperMat = new THREE.MeshStandardMaterial({
      color: 0xf8f7f2,
      roughness: 0.85,
      metalness: 0.0,
    });
    const brassMat = new THREE.MeshStandardMaterial({
      color: 0xc9a45a,
      roughness: 0.32,
      metalness: 0.72,
    });
    const deskSlabMat = new THREE.MeshStandardMaterial({
      color: 0xefece3,
      roughness: 0.78,
      metalness: 0.02,
    });

    // Desk plinth
    const plinth = new THREE.Mesh(
      new THREE.BoxGeometry(5.2, 0.16, 2.9),
      deskSlabMat,
    );
    plinth.position.set(0, -0.26, 0);
    stage.add(plinth);

    // Notebook 1 (left — Adit, pine cover + cream pages)
    const book1 = new THREE.Group();
    const b1Cover = new THREE.Mesh(
      new THREE.BoxGeometry(1.55, 0.14, 2.05),
      pineMat,
    );
    const b1Pages = new THREE.Mesh(
      new THREE.BoxGeometry(1.44, 0.16, 1.94),
      paperMat,
    );
    b1Pages.position.set(0.03, 0.04, 0);
    const b1Tab = new THREE.Mesh(
      new THREE.BoxGeometry(0.18, 0.03, 0.5),
      brassMat,
    );
    b1Tab.position.set(0.76, 0.12, -0.38);
    book1.add(b1Cover, b1Pages, b1Tab);
    book1.position.set(-1.35, -0.09, 0.1);
    book1.rotation.y = 0.14;
    stage.add(book1);

    // Notebook 2 (right — Pasangan, ink slate cover + stacked sheet)
    const book2 = new THREE.Group();
    const b2Cover = new THREE.Mesh(
      new THREE.BoxGeometry(1.5, 0.13, 1.98),
      inkMat,
    );
    const b2Pages = new THREE.Mesh(
      new THREE.BoxGeometry(1.4, 0.15, 1.88),
      paperMat,
    );
    b2Pages.position.set(-0.02, 0.04, 0);
    const b2Rule = new THREE.Mesh(
      new THREE.BoxGeometry(0.9, 0.02, 0.08),
      pineMat,
    );
    b2Rule.position.set(0, 0.125, -0.45);
    const b2Rule2 = new THREE.Mesh(
      new THREE.BoxGeometry(0.65, 0.02, 0.06),
      brassMat,
    );
    b2Rule2.position.set(-0.12, 0.125, -0.25);
    book2.add(b2Cover, b2Pages, b2Rule, b2Rule2);
    book2.position.set(1.25, -0.09, 0.25);
    book2.rotation.y = -0.18;
    stage.add(book2);

    // Minimalist desk timer clock in the center-back
    const clockGroup = new THREE.Group();
    const ring = new THREE.Mesh(
      new THREE.TorusGeometry(0.62, 0.075, 20, 48),
      pineMat,
    );
    const dial = new THREE.Mesh(
      new THREE.CylinderGeometry(0.56, 0.56, 0.08, 40),
      paperMat,
    );
    dial.rotation.x = Math.PI / 2;
    const handLong = new THREE.Mesh(
      new THREE.BoxGeometry(0.045, 0.36, 0.04),
      brassMat,
    );
    handLong.position.set(0, 0.14, 0.06);
    const handShort = new THREE.Mesh(
      new THREE.BoxGeometry(0.24, 0.045, 0.04),
      inkMat,
    );
    handShort.position.set(0.09, 0, 0.06);
    const stand = new THREE.Mesh(
      new THREE.BoxGeometry(0.58, 0.12, 0.32),
      inkMat,
    );
    stand.position.set(0, -0.66, 0);
    clockGroup.add(ring, dial, handLong, handShort, stand);
    clockGroup.position.set(0, 0.56, -0.65);
    stage.add(clockGroup);

    const prefersReducedMotion = window.matchMedia(
      "(prefers-reduced-motion: reduce)",
    ).matches;

    let targetRotY = -0.06;
    let targetRotX = 0.04;
    let rafId = 0;
    let running = true;

    const onPointerMove = (e: PointerEvent) => {
      if (prefersReducedMotion) return;
      const rect = container.getBoundingClientRect();
      const nx = ((e.clientX - rect.left) / Math.max(rect.width, 1) - 0.5) * 2;
      const ny = ((e.clientY - rect.top) / Math.max(rect.height, 1) - 0.5) * 2;
      targetRotY = nx * 0.22;
      targetRotX = ny * 0.08;
    };

    const onResize = () => {
      if (!container) return;
      const w = container.clientWidth || 360;
      const h = container.clientHeight || (compact ? 170 : 230);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
      renderer.render(scene, camera);
    };

    const onVisibility = () => {
      running = document.visibilityState === "visible";
      if (running && !prefersReducedMotion) {
        cancelAnimationFrame(rafId);
        rafId = requestAnimationFrame(animate);
      }
    };

    container.addEventListener("pointermove", onPointerMove);
    window.addEventListener("resize", onResize);
    document.addEventListener("visibilitychange", onVisibility);

    let t = 0;
    const animate = () => {
      if (!running) return;
      t += 0.012;
      stage.rotation.y += (targetRotY + Math.sin(t * 0.55) * 0.05 - stage.rotation.y) * 0.05;
      stage.rotation.x += (targetRotX - stage.rotation.x) * 0.05;
      clockGroup.position.y = 0.56 + Math.sin(t * 1.1) * 0.025;
      handLong.rotation.z = -t * 0.25;
      renderer.render(scene, camera);
      rafId = requestAnimationFrame(animate);
    };

    if (prefersReducedMotion) {
      stage.rotation.set(0.04, -0.06, 0);
      renderer.render(scene, camera);
    } else {
      rafId = requestAnimationFrame(animate);
    }

    return () => {
      running = false;
      cancelAnimationFrame(rafId);
      container.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("resize", onResize);
      document.removeEventListener("visibilitychange", onVisibility);
      renderer.dispose();
      [pineMat, inkMat, paperMat, brassMat, deskSlabMat].forEach((m) =>
        m.dispose(),
      );
    };
  }, [compact]);

  if (webglUnavailable) {
    return (
      <div
        className={`flex items-center justify-center rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)] p-6 text-center ${
          compact ? "h-[170px]" : "h-[230px]"
        }`}
        role="img"
        aria-label="Ilustrasi ruang belajar dua orang dengan dua buku catatan dan penanda waktu belajar"
      >
        <div className="space-y-1">
          <p className="text-sm font-semibold text-[var(--accent-primary)]">
            Ruang Belajar Editorial · CPNS TA 2026
          </p>
          <p className="text-xs text-[var(--text-secondary)]">
            Dua profil privat terisolasi · Mode grafis statis aktif
          </p>
        </div>
      </div>
    );
  }

  return (
    <div
      className="relative overflow-hidden rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)]/70"
      role="img"
      aria-label="Visual 3D editorial meja belajar dua orang dengan dua buku catatan dan jam belajar"
    >
      <div
        ref={containerRef}
        className={compact ? "h-[170px] w-full" : "h-[230px] w-full"}
      />
      <div className="pointer-events-none absolute bottom-2.5 right-3 rounded-full border border-[var(--border-hairline)] bg-[var(--bg-canvas)]/90 px-2.5 py-0.5 text-[11px] font-medium text-[var(--text-secondary)]">
        3D Editorial · Ruang Siap
      </div>
    </div>
  );
}
