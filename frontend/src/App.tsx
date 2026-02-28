import { useState, useRef } from 'react';
import { Viewport } from './viewport/Viewport';
import { useMeshWebSocket } from './viewport/useMeshWebSocket';

type ActiveItem =
  | { type: 'eigenform'; order: number }
  | { type: 'gallery'; id: string }
  | null;

const CATEGORY_LABELS: Record<string, string> = {
  Primitive: 'PRIMITIVES',
  Csg: 'CSG OPERATIONS',
  Blend: 'BLEND PROFILES',
  Showcase: 'SHOWCASE',
};

const CATEGORY_ORDER = ['Primitive', 'Csg', 'Blend', 'Showcase'];

function App() {
  const { geometry, metadata, connected, galleryEntries, requestEigenform, requestGalleryMesh } =
    useMeshWebSocket('ws://localhost:3001/ws');
  const [loading, setLoading] = useState(false);
  const [wireframe, setWireframe] = useState(false);
  const [activeItem, setActiveItem] = useState<ActiveItem>(null);
  const loadingRef = useRef(false);

  const handleEigenform = (order: number) => {
    setLoading(true);
    loadingRef.current = true;
    setActiveItem({ type: 'eigenform', order });
    requestEigenform(order);
  };

  const handleGalleryItem = (id: string) => {
    setLoading(true);
    loadingRef.current = true;
    setActiveItem({ type: 'gallery', id });
    requestGalleryMesh(id);
  };

  // Clear loading when metadata arrives
  if (loadingRef.current && metadata) {
    loadingRef.current = false;
    setTimeout(() => setLoading(false), 0);
  }

  const [exporting, setExporting] = useState<string | null>(null);

  const handleExport = async (format: string) => {
    if (activeItem?.type !== 'eigenform') return;
    setExporting(format);
    try {
      const resp = await fetch(`http://localhost:3001/export/${activeItem.order}/${format}`);
      if (!resp.ok) throw new Error(`Export failed: ${resp.status}`);
      const blob = await resp.blob();
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${metadata?.name ?? 'shape'}.${format}`;
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(url);
    } catch (err) {
      console.error('Export failed:', err);
    } finally {
      setExporting(null);
    }
  };

  const canExport = activeItem?.type === 'eigenform' && !loading && !exporting && metadata !== null;

  // Group gallery entries by category
  const grouped = CATEGORY_ORDER.map(cat => ({
    category: cat,
    label: CATEGORY_LABELS[cat] || cat,
    entries: galleryEntries.filter(e => e.category === cat),
  })).filter(g => g.entries.length > 0);

  const isActive = (type: string, key: string | number) => {
    if (!activeItem) return false;
    if (type === 'eigenform' && activeItem.type === 'eigenform') return activeItem.order === key;
    if (type === 'gallery' && activeItem.type === 'gallery') return activeItem.id === key;
    return false;
  };

  const buttonStyle = (active: boolean, disabled: boolean): React.CSSProperties => ({
    display: 'block',
    width: '100%',
    padding: '8px 10px',
    marginBottom: '4px',
    background: active ? '#1a3a5c' : '#1a1a2e',
    border: `1px solid ${active ? '#4a9eff' : '#333'}`,
    color: disabled ? '#555' : '#e0e0e0',
    cursor: disabled ? 'wait' : 'pointer',
    textAlign: 'left',
    borderRadius: '4px',
    fontFamily: 'monospace',
    fontSize: '11px',
  });

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh', background: '#0a0a1a', color: '#e0e0e0', fontFamily: 'monospace' }}>
      {/* Header */}
      <div style={{ padding: '12px 20px', borderBottom: '1px solid #333', display: 'flex', alignItems: 'center', gap: '20px' }}>
        <h1 style={{ margin: 0, fontSize: '18px', letterSpacing: '2px' }}>MONAD</h1>
        <span style={{ fontSize: '12px', color: connected ? '#4a9' : '#a44' }}>
          {connected ? 'Connected' : 'Disconnected'}
        </span>
        {loading && (
          <span style={{ fontSize: '12px', color: '#fa0', animation: 'pulse 1.5s infinite' }}>
            Computing mesh...
          </span>
        )}
        {!loading && metadata && (
          <span style={{ fontSize: '12px', color: '#888' }}>
            {metadata.name} | {metadata.vertices} vertices | {metadata.triangles} triangles
          </span>
        )}
      </div>

      {/* Main area */}
      <div style={{ flex: 1, display: 'flex', overflow: 'hidden' }}>
        {/* Sidebar */}
        <div style={{
          width: '220px',
          padding: '12px',
          borderRight: '1px solid #333',
          overflowY: 'auto',
          display: 'flex',
          flexDirection: 'column',
          gap: '16px',
        }}>
          {/* Eigenforms */}
          <div>
            <h3 style={{ margin: '0 0 8px', fontSize: '11px', color: '#888', letterSpacing: '1px' }}>EIGENFORMS</h3>
            {[
              { order: 0, name: 'Sphere', label: 'Order 0 — Primitive' },
              { order: 1, name: 'Cone', label: 'Order 1 — Rigid Transport' },
              { order: 2, name: 'Helix', label: 'Order 2 — Frame Transport' },
              { order: 3, name: 'Horn', label: 'Order 3 — Section Evolution' },
            ].map(({ order, name, label }) => (
              <button
                key={order}
                onClick={() => handleEigenform(order)}
                disabled={loading}
                style={buttonStyle(isActive('eigenform', order), loading)}
              >
                <strong>{name}</strong>
                {loading && activeItem?.type === 'eigenform' && activeItem.order === order && ' ...'}
                <br />
                <span style={{ color: '#666', fontSize: '10px' }}>{label}</span>
              </button>
            ))}
          </div>

          {/* Gallery — grouped by category */}
          {grouped.map(({ category, label, entries }) => (
            <div key={category}>
              <h3 style={{ margin: '0 0 8px', fontSize: '11px', color: '#888', letterSpacing: '1px' }}>{label}</h3>
              {entries.map(entry => (
                <button
                  key={entry.id}
                  onClick={() => handleGalleryItem(entry.id)}
                  disabled={loading}
                  style={buttonStyle(isActive('gallery', entry.id), loading)}
                  title={entry.description}
                >
                  {entry.name}
                </button>
              ))}
            </div>
          ))}

          {/* Export */}
          <div>
            <h3 style={{ margin: '0 0 8px', fontSize: '11px', color: '#888', letterSpacing: '1px' }}>EXPORT</h3>
            {['STL', 'OBJ', 'STEP'].map(format => (
              <button
                key={format}
                onClick={() => handleExport(format.toLowerCase())}
                disabled={!canExport}
                style={{
                  ...buttonStyle(exporting === format.toLowerCase(), !canExport),
                  textAlign: 'center',
                }}
              >
                {exporting === format.toLowerCase() ? `${format}...` : format}
              </button>
            ))}
            {activeItem?.type === 'gallery' && !loading && metadata && (
              <span style={{ fontSize: '10px', color: '#666', display: 'block', marginTop: '4px' }}>
                Export available for eigenforms
              </span>
            )}
          </div>

          {/* View controls */}
          <div>
            <h3 style={{ margin: '0 0 8px', fontSize: '11px', color: '#888', letterSpacing: '1px' }}>VIEW</h3>
            <button
              onClick={() => setWireframe(w => !w)}
              style={{
                ...buttonStyle(wireframe, false),
                textAlign: 'center',
              }}
            >
              Wireframe {wireframe ? 'ON' : 'OFF'}
            </button>
          </div>
        </div>

        {/* 3D Viewport */}
        <div style={{ flex: 1 }}>
          <Viewport geometry={geometry} wireframe={wireframe} />
        </div>
      </div>

      <style>{`
        @keyframes pulse {
          0%, 100% { opacity: 1; }
          50% { opacity: 0.4; }
        }
      `}</style>
    </div>
  );
}

export default App;
