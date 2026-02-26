import { useRef, useEffect } from 'react';
import * as THREE from 'three';

interface ViewportProps {
  geometry: THREE.BufferGeometry | null;
}

export function Viewport({ geometry }: ViewportProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const rendererRef = useRef<THREE.WebGLRenderer | null>(null);
  const sceneRef = useRef<THREE.Scene | null>(null);
  const cameraRef = useRef<THREE.PerspectiveCamera | null>(null);
  const meshRef = useRef<THREE.Mesh | null>(null);

  useEffect(() => {
    if (!containerRef.current) return;

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x1a1a2e);
    sceneRef.current = scene;

    const camera = new THREE.PerspectiveCamera(
      60,
      containerRef.current.clientWidth / containerRef.current.clientHeight,
      0.1,
      1000
    );
    camera.position.set(40, 30, 40);
    camera.lookAt(0, 10, 0);
    cameraRef.current = camera;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(containerRef.current.clientWidth, containerRef.current.clientHeight);
    renderer.setPixelRatio(window.devicePixelRatio);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.4;
    containerRef.current.appendChild(renderer.domElement);
    rendererRef.current = renderer;

    // Lighting: hemisphere ambient + 3-point directional (key / fill / rim)
    const hemi = new THREE.HemisphereLight(0x8899bb, 0x445566, 0.6);
    scene.add(hemi);
    const key = new THREE.DirectionalLight(0xfff0e0, 1.2);
    key.position.set(50, 60, 40);
    scene.add(key);
    const fill = new THREE.DirectionalLight(0x8899cc, 0.5);
    fill.position.set(-40, 10, -30);
    scene.add(fill);
    const rim = new THREE.DirectionalLight(0xaabbff, 0.4);
    rim.position.set(-10, -30, 50);
    scene.add(rim);

    // Grid helper
    const grid = new THREE.GridHelper(100, 20, 0x333355, 0x222244);
    scene.add(grid);

    // Simple orbit mouse control
    let isDragging = false;
    let prevX = 0, prevY = 0;
    let rotX = 0.5, rotY = 0.3;
    const radius = 60;

    const updateCamera = () => {
      camera.position.x = radius * Math.sin(rotX) * Math.cos(rotY);
      camera.position.y = radius * Math.sin(rotY) + 10;
      camera.position.z = radius * Math.cos(rotX) * Math.cos(rotY);
      camera.lookAt(0, 10, 0);
    };
    updateCamera();

    const onMouseDown = (e: MouseEvent) => { isDragging = true; prevX = e.clientX; prevY = e.clientY; };
    const onMouseUp = () => { isDragging = false; };
    const onMouseMove = (e: MouseEvent) => {
      if (!isDragging) return;
      rotX += (e.clientX - prevX) * 0.01;
      rotY += (e.clientY - prevY) * 0.01;
      rotY = Math.max(-1.2, Math.min(1.2, rotY));
      prevX = e.clientX;
      prevY = e.clientY;
      updateCamera();
    };

    renderer.domElement.addEventListener('mousedown', onMouseDown);
    window.addEventListener('mouseup', onMouseUp);
    window.addEventListener('mousemove', onMouseMove);

    let animId: number;
    const animate = () => {
      animId = requestAnimationFrame(animate);
      renderer.render(scene, camera);
    };
    animate();

    const onResize = () => {
      if (!containerRef.current) return;
      camera.aspect = containerRef.current.clientWidth / containerRef.current.clientHeight;
      camera.updateProjectionMatrix();
      renderer.setSize(containerRef.current.clientWidth, containerRef.current.clientHeight);
    };
    window.addEventListener('resize', onResize);

    return () => {
      cancelAnimationFrame(animId);
      renderer.dispose();
      renderer.domElement.remove();
      window.removeEventListener('resize', onResize);
      window.removeEventListener('mouseup', onMouseUp);
      window.removeEventListener('mousemove', onMouseMove);
    };
  }, []);

  useEffect(() => {
    if (!sceneRef.current || !geometry) return;

    if (meshRef.current) {
      sceneRef.current.remove(meshRef.current);
      meshRef.current.geometry.dispose();
    }

    const material = new THREE.MeshStandardMaterial({
      color: 0x5a9eff,
      metalness: 0.15,
      roughness: 0.45,
      side: THREE.DoubleSide,
    });

    const mesh = new THREE.Mesh(geometry, material);
    sceneRef.current.add(mesh);
    meshRef.current = mesh;
  }, [geometry]);

  return <div ref={containerRef} style={{ width: '100%', height: '100%' }} />;
}
