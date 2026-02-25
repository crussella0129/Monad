import { useState } from 'react';
import { Viewport } from './viewport/Viewport';
import { useMeshWebSocket } from './viewport/useMeshWebSocket';

function App() {
  const { geometry, metadata, connected, requestEigenform } =
    useMeshWebSocket('ws://localhost:3001/ws');
  const [loading, setLoading] = useState(false);
  const [pendingOrder, setPendingOrder] = useState<number | null>(null);

  const handleRequest = (order: number) => {
    setLoading(true);
    setPendingOrder(order);
    requestEigenform(order);
  };

  // Clear loading when we receive new metadata
  const displayMetadata = metadata;
  if (loading && metadata && metadata.order === pendingOrder) {
    // Will clear on next render cycle
    setTimeout(() => { setLoading(false); setPendingOrder(null); }, 0);
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh', background: '#0a0a1a', color: '#e0e0e0', fontFamily: 'monospace' }}>
      {/* Header */}
      <div style={{ padding: '12px 20px', borderBottom: '1px solid #333', display: 'flex', alignItems: 'center', gap: '20px' }}>
        <h1 style={{ margin: 0, fontSize: '18px', letterSpacing: '2px' }}>MONAD</h1>
        <span style={{ fontSize: '12px', color: connected ? '#4a9' : '#a44' }}>
          {connected ? 'Connected' : 'Disconnected'}
        </span>
        {loading && (
          <span style={{ fontSize: '12px', color: '#fa0' }}>
            Computing mesh...
          </span>
        )}
        {!loading && displayMetadata && (
          <span style={{ fontSize: '12px', color: '#888' }}>
            {displayMetadata.name} | {displayMetadata.vertices} vertices | {displayMetadata.triangles} triangles
          </span>
        )}
      </div>

      {/* Main area */}
      <div style={{ flex: 1, display: 'flex' }}>
        {/* Sidebar: Order selector */}
        <div style={{ width: '200px', padding: '16px', borderRight: '1px solid #333' }}>
          <h3 style={{ margin: '0 0 12px', fontSize: '13px', color: '#888' }}>EIGENFORMS</h3>
          {[
            { order: 0, name: 'Sphere', label: 'Order 0 — Primitive' },
            { order: 1, name: 'Cone', label: 'Order 1 — Rigid Transport' },
            { order: 2, name: 'Helix', label: 'Order 2 — Frame Transport' },
            { order: 3, name: 'Horn', label: 'Order 3 — Section Evolution' },
          ].map(({ order, name, label }) => (
            <button
              key={order}
              onClick={() => handleRequest(order)}
              disabled={loading}
              style={{
                display: 'block',
                width: '100%',
                padding: '10px',
                marginBottom: '8px',
                background: metadata?.order === order ? '#1a3a5c' : '#1a1a2e',
                border: `1px solid ${metadata?.order === order ? '#4a9eff' : '#333'}`,
                color: loading ? '#666' : '#e0e0e0',
                cursor: loading ? 'wait' : 'pointer',
                textAlign: 'left',
                borderRadius: '4px',
                fontFamily: 'monospace',
                fontSize: '12px',
                opacity: loading && pendingOrder === order ? 0.7 : 1,
              }}
            >
              <strong>{name}</strong>
              {loading && pendingOrder === order && ' ...'}
              <br />
              <span style={{ color: '#888', fontSize: '10px' }}>{label}</span>
            </button>
          ))}
        </div>

        {/* 3D Viewport */}
        <div style={{ flex: 1 }}>
          <Viewport geometry={geometry} />
        </div>
      </div>
    </div>
  );
}

export default App;
