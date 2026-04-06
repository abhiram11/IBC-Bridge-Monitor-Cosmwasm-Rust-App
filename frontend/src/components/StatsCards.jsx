/**
 * StatsCards — Top-level summary metrics for the IBC bridge.
 * Displays total packets, per-chain counts, and latest sequence observed.
 */
export default function StatsCards({ packets }) {
  const totalPackets = packets.length;
  const chainACt = packets.filter(p => p.chain_id === 'chain-a').length;
  const chainBCt = packets.filter(p => p.chain_id === 'chain-b').length;
  const latestSeq = packets.length > 0
    ? Math.max(...packets.map(p => p.sequence))
    : 0;

  return (
    <div className="stats-grid">
      <div className="stat-card cyan" id="stat-total">
        <div className="stat-label">Total Packets</div>
        <div className="stat-value cyan">{totalPackets}</div>
        <div className="stat-sub">Indexed from both chains</div>
      </div>

      <div className="stat-card purple" id="stat-chain-a">
        <div className="stat-label">Chain A Events</div>
        <div className="stat-value purple">{chainACt}</div>
        <div className="stat-sub">wasmd-1 origin</div>
      </div>

      <div className="stat-card green" id="stat-chain-b">
        <div className="stat-label">Chain B Events</div>
        <div className="stat-value green">{chainBCt}</div>
        <div className="stat-sub">wasmd-2 origin</div>
      </div>

      <div className="stat-card amber" id="stat-latest-seq">
        <div className="stat-label">Latest Sequence</div>
        <div className="stat-value amber">{latestSeq}</div>
        <div className="stat-sub">Highest packet seq seen</div>
      </div>
    </div>
  );
}
