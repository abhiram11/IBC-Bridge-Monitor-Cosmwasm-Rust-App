import { useState, useEffect, useCallback } from 'react';

const API_BASE = 'http://localhost:3001';

/**
 * Custom hook to fetch IBC packets from the Axum backend.
 * Polls on a configurable interval and exposes loading/error state.
 */
export function usePackets(pollIntervalMs = 5000) {
  const [packets, setPackets] = useState([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);
  const [lastFetched, setLastFetched] = useState(null);

  const fetchPackets = useCallback(async () => {
    try {
      setLoading(true);
      const res = await fetch(`${API_BASE}/api/packets`);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data = await res.json();
      setPackets(data);
      setError(null);
      setLastFetched(new Date());
    } catch (err) {
      setError(err.message);
      // Keep stale data visible on error
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    fetchPackets();
    const id = setInterval(fetchPackets, pollIntervalMs);
    return () => clearInterval(id);
  }, [fetchPackets, pollIntervalMs]);

  return { packets, loading, error, lastFetched, refetch: fetchPackets };
}
