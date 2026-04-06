/**
 * BridgeVisualizer — Animated visual showing the IBC bridge
 * between Chain A and Chain B with traveling packet dots.
 */
export default function BridgeVisualizer({ packets }) {
  const hasTraffic = packets.length > 0;

  return (
    <section className="bridge-section">
      <h2 className="section-title">Bridge Status</h2>
      <div className="bridge-visualizer" id="bridge-viz">
        {/* Chain A Node */}
        <div className="chain-node">
          <div className="chain-orb chain-a">A</div>
          <div className="chain-name">Chain A</div>
          <div className="chain-id">wasmd-1</div>
        </div>

        {/* Animated Connection */}
        <div className="bridge-connection">
          <div className="bridge-line" />
          <div className="bridge-label">IBC / Hermes Relayer</div>

          {/* Forward-traveling dots (Chain A → Chain B) */}
          {hasTraffic && (
            <>
              <div className="packet-dot forward" />
              <div className="packet-dot forward" />
              <div className="packet-dot forward" />
            </>
          )}

          {/* Reverse-traveling dots (Chain B → Chain A) */}
          {hasTraffic && (
            <>
              <div className="packet-dot reverse" />
              <div className="packet-dot reverse" />
            </>
          )}
        </div>

        {/* Chain B Node */}
        <div className="chain-node">
          <div className="chain-orb chain-b">B</div>
          <div className="chain-name">Chain B</div>
          <div className="chain-id">wasmd-2</div>
        </div>
      </div>
    </section>
  );
}
