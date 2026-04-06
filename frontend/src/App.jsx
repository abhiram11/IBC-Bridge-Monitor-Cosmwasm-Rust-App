import StatsCards from './components/StatsCards';
import BridgeVisualizer from './components/BridgeVisualizer';
import PacketTable from './components/PacketTable';
import { usePackets } from './hooks/usePackets';

/**
 * App — Root component for the IBC Bridge Monitor dashboard.
 * Polls the Axum backend every 5 seconds and renders the full UI.
 */
export default function App() {
  const { packets, loading, error, lastFetched, refetch } = usePackets(5000);

  return (
    <>
      {/* Animated grid background */}
      <div className="app-background" />

      <div className="app-container">
        {/* ── Header ── */}
        <header className="app-header" id="app-header">
          <div className="header-left">
            <div className="logo-icon">IBC</div>
            <div className="header-title">
              <h1>Bridge Monitor</h1>
              <span>Cross-Chain Packet Indexer</span>
            </div>
          </div>

          <div className="header-status" id="connection-status">
            <span className={`status-dot ${error ? 'offline' : 'online'}`} />
            {error
              ? `Backend offline — ${error}`
              : lastFetched
                ? `Live · Updated ${lastFetched.toLocaleTimeString()}`
                : 'Connecting…'
            }
          </div>
        </header>

        {/* ── Stats Cards ── */}
        <StatsCards packets={packets} />

        {/* ── Bridge Visualizer ── */}
        <BridgeVisualizer packets={packets} />

        {/* ── Packet Table ── */}
        <PacketTable packets={packets} loading={loading} onRefresh={refetch} />

        {/* ── Footer ── */}
        <footer className="app-footer">
          IBC Bridge Monitor · Built with{' '}
          <a href="https://github.com/nicholasgasior/rust-axum" target="_blank" rel="noopener">Rust/Axum</a>
          {' '}+{' '}
          <a href="https://react.dev" target="_blank" rel="noopener">React</a>
          {' '}· Educational Project
        </footer>
      </div>
    </>
  );
}
