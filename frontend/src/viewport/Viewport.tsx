import { useRef, useEffect } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

interface ViewportProps {
  geometry: THREE.BufferGeometry | null;
  wireframe?: boolean;
}

export function Viewport({ geometry, wireframe = false }: ViewportProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const rendererRef = useRef<THREE.WebGLRenderer | null>(null);
  const sceneRef = useRef<THREE.Scene | null>(null);
  const cameraRef = useRef<THREE.PerspectiveCamera | null>(null);
  const controlsRef = useRef<OrbitControls | null>(null);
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
    cameraRef.current = camera;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(containerRef.current.clientWidth, containerRef.current.clientHeight);
    renderer.setPixelRatio(window.devicePixelRatio);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.4;
    containerRef.current.appendChild(renderer.domElement);
    rendererRef.current = renderer;

    // OrbitControls: orbit (left-drag), zoom (scroll), pan (right-drag)
    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;
    controls.target.set(0, 10, 0);
    controls.update();
    controlsRef.current = controls;

    // Lighting: hemisphere ambient + 3-point directional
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

    let animId: number;
    const animate = () => {
      animId = requestAnimationFrame(animate);
      controls.update();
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
      controls.dispose();
      renderer.dispose();
      renderer.domElement.remove();
      window.removeEventListener('resize', onResize);
    };
  }, []);

  // Update mesh and auto-center camera
  useEffect(() => {
    if (!sceneRef.current || !cameraRef.current || !controlsRef.current || !geometry) return;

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

    // Auto-center camera on mesh bounding box
    geometry.computeBoundingBox();
    const box = geometry.boundingBox;
    if (box) {
      const center = new THREE.Vector3();
      box.getCenter(center);
      const size = new THREE.Vector3();
      box.getSize(size);
      const maxDim = Math.max(size.x, size.y, size.z);
      const distance = maxDim * 1.8;

      controlsRef.current.target.copy(center);
      cameraRef.current.position.set(
        center.x + distance * 0.6,
        center.y + distance * 0.4,
        center.z + distance * 0.6
      );
      controlsRef.current.update();
    }
  }, [geometry]);

  // Wireframe toggle
  useEffect(() => {
    if (meshRef.current) {
      (meshRef.current.material as THREE.MeshStandardMaterial).wireframe = wireframe;
    }
  }, [wireframe]);

  return <div ref={containerRef} style={{ width: '100%', height: '100%' }} />;
}
