const STATUS_OK = "#00ff41";
const BG_CARD = "#111";
const BORDER = "#222";
const TEXT_DIM = "#888";

interface ScanProgressProps {
  progress: { scanned: number; total: number; percent: number } | null;
  isScanning: boolean;
  duration: number | null; // ms
  scanType: "ping" | "port" | null;
}

function ScanProgress({
  progress,
  isScanning,
  duration,
  scanType,
}: ScanProgressProps) {
  if (!progress && !isScanning) {
    return null;
  }

  const percent = progress?.percent || 0;
  const scanned = progress?.scanned || 0;
  const total = progress?.total || 0;

  const formatDuration = (ms: number | null) => {
    if (ms === null) return "0.0s";
    return (ms / 1000).toFixed(1) + "s";
  };

  const scanTypeLabel = scanType === "ping" ? "Ping Sweep" : "Port Scan";

  return (
    <div
      style={{
        backgroundColor: BG_CARD,
        border: `1px solid ${BORDER}`,
        borderRadius: "4px",
        padding: "20px",
        marginBottom: "20px",
      }}
    >
      {/* Progress Bar */}
      <div
        style={{
          width: "100%",
          height: "32px",
          backgroundColor: "#0d0d0d",
          borderRadius: "4px",
          overflow: "hidden",
          position: "relative",
          marginBottom: "12px",
          border: `1px solid ${BORDER}`,
        }}
      >
        <div
          style={{
            width: `${percent}%`,
            height: "100%",
            backgroundColor: STATUS_OK,
            transition: "width 0.3s ease",
          }}
        />
        <div
          style={{
            position: "absolute",
            top: 0,
            left: 0,
            right: 0,
            bottom: 0,
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            color: percent > 50 ? "#000" : STATUS_OK,
            fontFamily: "Consolas, Monaco, 'Courier New', monospace",
            fontSize: "0.875rem",
            fontWeight: 600,
          }}
        >
          {percent.toFixed(1)}%
        </div>
      </div>

      {/* Stats Row */}
      <div
        style={{
          display: "flex",
          gap: "20px",
          fontSize: "0.875rem",
          color: TEXT_DIM,
          fontFamily: "Consolas, Monaco, 'Courier New', monospace",
        }}
      >
        <div>
          <span style={{ color: STATUS_OK }}>Scanned:</span> {scanned}/{total}
        </div>
        <div>
          <span style={{ color: STATUS_OK }}>Elapsed:</span>{" "}
          {formatDuration(duration)}
        </div>
        {scanType && (
          <div>
            <span style={{ color: STATUS_OK }}>Type:</span> {scanTypeLabel}
          </div>
        )}
      </div>

      {/* Completion Message */}
      {!isScanning && progress && (
        <div
          style={{
            marginTop: "12px",
            padding: "8px 12px",
            backgroundColor: "#0d0d0d",
            borderRadius: "4px",
            border: `1px solid ${STATUS_OK}`,
            color: STATUS_OK,
            fontSize: "0.875rem",
            fontFamily: "Consolas, Monaco, 'Courier New', monospace",
          }}
        >
          Scan complete: {scanned} hosts scanned in {formatDuration(duration)}
        </div>
      )}
    </div>
  );
}

export default ScanProgress;
