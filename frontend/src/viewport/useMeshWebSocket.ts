import { useState, useCallback, useRef, useEffect } from 'react';
import * as THREE from 'three';

interface MeshMetadata {
  name: string;
  order: number;
  vertices: number;
  triangles: number;
}

export function useMeshWebSocket(url: string) {
  const [geometry, setGeometry] = useState<THREE.BufferGeometry | null>(null);
  const [metadata, setMetadata] = useState<MeshMetadata | null>(null);
  const [connected, setConnected] = useState(false);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    const ws = new WebSocket(url);
    ws.binaryType = 'arraybuffer';
    wsRef.current = ws;

    ws.onopen = () => setConnected(true);
    ws.onclose = () => setConnected(false);

    ws.onmessage = (event: MessageEvent) => {
      if (event.data instanceof ArrayBuffer) {
        const view = new DataView(event.data);
        let offset = 0;

        const vertexCount = view.getUint32(offset, true);
        offset += 4;

        const positions = new Float32Array(vertexCount * 3);
        for (let i = 0; i < vertexCount * 3; i++) {
          positions[i] = view.getFloat32(offset, true);
          offset += 4;
        }

        const normals = new Float32Array(vertexCount * 3);
        for (let i = 0; i < vertexCount * 3; i++) {
          normals[i] = view.getFloat32(offset, true);
          offset += 4;
        }

        const indexCount = view.getUint32(offset, true);
        offset += 4;

        const indices = new Uint32Array(indexCount);
        for (let i = 0; i < indexCount; i++) {
          indices[i] = view.getUint32(offset, true);
          offset += 4;
        }

        const geo = new THREE.BufferGeometry();
        geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
        geo.setAttribute('normal', new THREE.BufferAttribute(normals, 3));
        geo.setIndex(new THREE.BufferAttribute(indices, 1));

        // Recompute vertex normals from mesh topology for consistent lighting.
        // The backend SDF-gradient normals can have artifacts at capsule
        // boundaries and non-cubic bounding box edges; mesh-derived normals
        // are always consistent with face winding order.
        geo.computeVertexNormals();

        setGeometry(geo);
      } else if (typeof event.data === 'string') {
        try {
          setMetadata(JSON.parse(event.data) as MeshMetadata);
        } catch {
          // ignore malformed JSON
        }
      }
    };

    return () => ws.close();
  }, [url]);

  const requestEigenform = useCallback((order: number) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify({ action: 'eigenform', order }));
    }
  }, []);

  return { geometry, metadata, connected, requestEigenform };
}
