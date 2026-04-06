/**
 * PacketTable — Displays the indexed IBC packets in a styled table.
 * Shows chain badge, sequence number, source/dest port+channel, data, and timestamp.
 */

/* Refresh icon as inline SVG */
const RefreshIcon = () => (
  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <path d="M21.5 2v6h-6M2.5 22v-6h6M2 11.5a10 10 0 0 1 18.8-4.3M22 12.5a10 10 0 0 1-18.8 4.2" />
  </svg>
);

export default function PacketTable({ packets, loading, onRefresh }) {
  /**
   * Format a raw ISO/SQLite timestamp into a human-friendly relative string.
   */
  function formatTime(ts) {
    if (!ts) return '—';
    try {
      const date = new Date(ts + 'Z'); // SQLite timestamps are UTC
      const now = new Date();
      const diffSec = Math.floor((now - date) / 1000);

      if (diffSec < 60) return `${diffSec}s ago`;
      if (diffSec < 3600) return `${Math.floor(diffSec / 60)}m ago`;
      if (diffSec < 86400) return `${Math.floor(diffSec / 3600)}h ago`;
      return date.toLocaleDateString();
    } catch {
      return ts;
    }
  }

  return (
    <section className="table-section">
      <div className="table-header">
        <div className="table-header-left">
          <h2 className="section-title" style={{ marginBottom: 0 }}>Packet Feed</h2>
          <span className="packet-count-badge" id="packet-count">
            {packets.length} packets
          </span>
        </div>
        <button
          className={`refresh-btn ${loading ? 'spinning' : ''}`}
          onClick={onRefresh}
          id="refresh-button"
          disabled={loading}
        >
          <RefreshIcon />
          {loading ? 'Fetching…' : 'Refresh'}
        </button>
      </div>

      <div className="table-container">
        {packets.length === 0 ? (
          <div className="empty-state" id="empty-state">
            <div className="empty-icon">📡</div>
            <div className="empty-title">No packets indexed yet</div>
            <div className="empty-subtitle">
              Start the Docker testnet and send an IBC transfer — packets will
              appear here in real time.
            </div>
          </div>
        ) : (
          <table className="packet-table" id="packet-table">
            <thead>
              <tr>
                <th>Chain</th>
                <th>Seq</th>
                <th>Source</th>
                <th>Destination</th>
                <th>Data</th>
                <th>Time</th>
              </tr>
            </thead>
            <tbody>
              {packets.map((pkt, index) => (
                <tr key={pkt.id ?? index} style={{ animationDelay: `${index * 40}ms` }}>
                  <td>
                    <span className={`chain-badge ${pkt.chain_id === 'chain-a' ? 'chain-a' : 'chain-b'}`}>
                      <span className="chain-badge-dot" />
                      {pkt.chain_id}
                    </span>
                  </td>
                  <td>
                    <span className="seq-num">#{pkt.sequence}</span>
                  </td>
                  <td>
                    <div className="port-channel">
                      <span className="port-name">{pkt.source_port || '—'}</span>
                      <span className="channel-name">{pkt.source_channel || '—'}</span>
                    </div>
                  </td>
                  <td>
                    <div className="port-channel">
                      <span className="port-name">{pkt.destination_port || '—'}</span>
                      <span className="channel-name">{pkt.destination_channel || '—'}</span>
                    </div>
                  </td>
                  <td>
                    <span className="data-cell" title={pkt.data}>
                      {pkt.data || '—'}
                    </span>
                  </td>
                  <td>
                    <span className="timestamp">{formatTime(pkt.timestamp)}</span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </section>
  );
}
