import { useState, useCallback, useRef, useEffect } from 'react';
import * as THREE from 'three';

interface TopologyInfo {
  valid: boolean;
  euler: number;
  genus: number | null;
  faces: number;
}

interface MeshMetadata {
  name: string;
  order?: number;
  id?: string;
  vertices: number;
  triangles: number;
  topology?: TopologyInfo;
}

interface GalleryEntry {
  id: string;
  category: string;
  name: string;
  description: string;
}

export function useMeshWebSocket(url: string) {
  const [geometry, setGeometry] = useState<THREE.BufferGeometry | null>(null);
  const [metadata, setMetadata] = useState<MeshMetadata | null>(null);
  const [connected, setConnected] = useState(false);
  const [galleryEntries, setGalleryEntries] = useState<GalleryEntry[]>([]);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    const ws = new WebSocket(url);
    ws.binaryType = 'arraybuffer';
    wsRef.current = ws;

    ws.onopen = () => {
      setConnected(true);
      // Auto-fetch gallery list on connect
      ws.send(JSON.stringify({ action: 'gallery_list' }));
    };
    ws.onclose = () => setConnected(false);

    ws.onmessage = (event: MessageEvent) => {
      if (event.data instanceof ArrayBuffer) {
        // Binary mesh data — parse vertices, normals, indices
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

        setGeometry(geo);
      } else if (typeof event.data === 'string') {
        try {
          const parsed = JSON.parse(event.data);
          if (Array.isArray(parsed)) {
            // Gallery entries list
            setGalleryEntries(parsed as GalleryEntry[]);
          } else if (parsed.name && parsed.vertices !== undefined) {
            // Mesh metadata (eigenform or gallery)
            setMetadata(parsed as MeshMetadata);
          }
          // Ignore error messages and other JSON silently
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

  const requestGalleryMesh = useCallback((id: string) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify({ action: 'gallery_mesh', id }));
    }
  }, []);

  return { geometry, metadata, connected, galleryEntries, requestEigenform, requestGalleryMesh };
}
