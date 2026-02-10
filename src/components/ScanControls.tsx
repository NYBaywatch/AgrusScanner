import { useState } from "react";

interface ScanControlsProps {
  onStartPingSweep: (config: {
    range: string;
    timeoutMs: number;
    concurrency: number;
  }) => void;
  onStartPortScan: (config: {
    range: string;
    portPreset: string;
    customPorts?: string;
    timeoutMs: number;
    concurrency: number;
  }) => void;
  onCancel: () => void;
  isScanning: boolean;
  defaultSubnet: string | null;
}

const STATUS_ERR = "#ff3333";
const STATUS_OK = "#00ff41";
const BG_CARD = "#111";
const BORDER = "#222";
const TEXT_DIM = "#888";

function ScanControls({
  onStartPingSweep,
  onStartPortScan,
  onCancel,
  isScanning,
  defaultSubnet,
}: ScanControlsProps) {
  const [range, setRange] = useState(defaultSubnet || "192.168.1.0/24");
  const [portPreset, setPortPreset] = useState("simple");
  const [customPorts, setCustomPorts] = useState("");
  const [timeoutMs, setTimeoutMs] = useState(500);
  const [concurrency, setConcurrency] = useState(50);

  const presets = [
    { id: "simple", label: "Simple" },
    { id: "full", label: "Full" },
    { id: "ai_ports", label: "AI Ports" },
    { id: "custom", label: "Custom" },
  ];

  const handlePingSweep = () => {
    onStartPingSweep({ range, timeoutMs, concurrency });
  };

  const handlePortScan = () => {
    onStartPortScan({
      range,
      portPreset,
      customPorts: portPreset === "custom" ? customPorts : undefined,
      timeoutMs,
      concurrency,
    });
  };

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
      {/* IP Range Input */}
      <div style={{ marginBottom: "16px" }}>
        <label
          style={{
            display: "block",
            fontSize: "0.875rem",
            color: TEXT_DIM,
            marginBottom: "6px",
            textTransform: "uppercase",
            letterSpacing: "0.5px",
          }}
        >
          IP Range
        </label>
        <input
          type="text"
          value={range}
          onChange={(e) => setRange(e.target.value)}
          placeholder="192.168.1.0/24 or 192.168.1.1-254"
          disabled={isScanning}
          style={{
            width: "100%",
            backgroundColor: "#0d0d0d",
            border: `1px solid #333`,
            borderRadius: "4px",
            padding: "8px 12px",
            color: "#e0e0e0",
            fontFamily: "Consolas, Monaco, 'Courier New', monospace",
            fontSize: "0.875rem",
            outline: "none",
          }}
          onFocus={(e) => {
            e.target.style.borderColor = STATUS_OK;
          }}
          onBlur={(e) => {
            e.target.style.borderColor = "#333";
          }}
        />
      </div>

      {/* Port Preset Selector */}
      <div style={{ marginBottom: "16px" }}>
        <label
          style={{
            display: "block",
            fontSize: "0.875rem",
            color: TEXT_DIM,
            marginBottom: "6px",
            textTransform: "uppercase",
            letterSpacing: "0.5px",
          }}
        >
          Port Preset
        </label>
        <div style={{ display: "flex", gap: "8px" }}>
          {presets.map((preset) => (
            <button
              key={preset.id}
              onClick={() => setPortPreset(preset.id)}
              disabled={isScanning}
              style={{
                backgroundColor:
                  portPreset === preset.id ? STATUS_OK : "#0d0d0d",
                color: portPreset === preset.id ? "#000" : "#e0e0e0",
                border: `1px solid ${portPreset === preset.id ? STATUS_OK : "#333"}`,
                borderRadius: "20px",
                padding: "6px 16px",
                fontSize: "0.875rem",
                fontFamily: "Consolas, Monaco, 'Courier New', monospace",
                cursor: isScanning ? "not-allowed" : "pointer",
                outline: "none",
                transition: "all 0.2s",
                fontWeight: portPreset === preset.id ? 600 : 400,
              }}
            >
              {preset.label}
            </button>
          ))}
        </div>
      </div>

      {/* Custom Ports Input */}
      {portPreset === "custom" && (
        <div style={{ marginBottom: "16px" }}>
          <label
            style={{
              display: "block",
              fontSize: "0.875rem",
              color: TEXT_DIM,
              marginBottom: "6px",
              textTransform: "uppercase",
              letterSpacing: "0.5px",
            }}
          >
            Custom Ports
          </label>
          <input
            type="text"
            value={customPorts}
            onChange={(e) => setCustomPorts(e.target.value)}
            placeholder="80,443,8000-9000"
            disabled={isScanning}
            style={{
              width: "100%",
              backgroundColor: "#0d0d0d",
              border: `1px solid #333`,
              borderRadius: "4px",
              padding: "8px 12px",
              color: "#e0e0e0",
              fontFamily: "Consolas, Monaco, 'Courier New', monospace",
              fontSize: "0.875rem",
              outline: "none",
            }}
            onFocus={(e) => {
              e.target.style.borderColor = STATUS_OK;
            }}
            onBlur={(e) => {
              e.target.style.borderColor = "#333";
            }}
          />
        </div>
      )}

      {/* Settings Row */}
      <div
        style={{
          display: "flex",
          gap: "16px",
          marginBottom: "16px",
        }}
      >
        <div style={{ flex: 1 }}>
          <label
            style={{
              display: "block",
              fontSize: "0.875rem",
              color: TEXT_DIM,
              marginBottom: "6px",
            }}
          >
            Timeout (ms)
          </label>
          <input
            type="number"
            value={timeoutMs}
            onChange={(e) => setTimeoutMs(Number(e.target.value))}
            disabled={isScanning}
            style={{
              width: "100%",
              backgroundColor: "#0d0d0d",
              border: `1px solid #333`,
              borderRadius: "4px",
              padding: "8px 12px",
              color: "#e0e0e0",
              fontFamily: "Consolas, Monaco, 'Courier New', monospace",
              fontSize: "0.875rem",
              outline: "none",
            }}
            onFocus={(e) => {
              e.target.style.borderColor = STATUS_OK;
            }}
            onBlur={(e) => {
              e.target.style.borderColor = "#333";
            }}
          />
        </div>
        <div style={{ flex: 1 }}>
          <label
            style={{
              display: "block",
              fontSize: "0.875rem",
              color: TEXT_DIM,
              marginBottom: "6px",
            }}
          >
            Threads
          </label>
          <input
            type="number"
            value={concurrency}
            onChange={(e) => setConcurrency(Number(e.target.value))}
            disabled={isScanning}
            style={{
              width: "100%",
              backgroundColor: "#0d0d0d",
              border: `1px solid #333`,
              borderRadius: "4px",
              padding: "8px 12px",
              color: "#e0e0e0",
              fontFamily: "Consolas, Monaco, 'Courier New', monospace",
              fontSize: "0.875rem",
              outline: "none",
            }}
            onFocus={(e) => {
              e.target.style.borderColor = STATUS_OK;
            }}
            onBlur={(e) => {
              e.target.style.borderColor = "#333";
            }}
          />
        </div>
      </div>

      {/* Action Buttons */}
      <div style={{ display: "flex", gap: "12px" }}>
        <button
          onClick={handlePingSweep}
          disabled={isScanning}
          style={{
            flex: 1,
            backgroundColor: isScanning ? "#0d0d0d" : STATUS_OK,
            color: isScanning ? TEXT_DIM : "#000",
            border: `1px solid ${isScanning ? "#333" : STATUS_OK}`,
            borderRadius: "4px",
            padding: "10px 16px",
            fontSize: "0.875rem",
            fontFamily: "Consolas, Monaco, 'Courier New', monospace",
            fontWeight: 600,
            cursor: isScanning ? "not-allowed" : "pointer",
            outline: "none",
            transition: "all 0.2s",
          }}
        >
          Ping Sweep
        </button>
        <button
          onClick={handlePortScan}
          disabled={isScanning}
          style={{
            flex: 1,
            backgroundColor: isScanning ? "#0d0d0d" : STATUS_OK,
            color: isScanning ? TEXT_DIM : "#000",
            border: `1px solid ${isScanning ? "#333" : STATUS_OK}`,
            borderRadius: "4px",
            padding: "10px 16px",
            fontSize: "0.875rem",
            fontFamily: "Consolas, Monaco, 'Courier New', monospace",
            fontWeight: 600,
            cursor: isScanning ? "not-allowed" : "pointer",
            outline: "none",
            transition: "all 0.2s",
          }}
        >
          Port Scan
        </button>
        {isScanning && (
          <button
            onClick={onCancel}
            style={{
              backgroundColor: STATUS_ERR,
              color: "#fff",
              border: `1px solid ${STATUS_ERR}`,
              borderRadius: "4px",
              padding: "10px 16px",
              fontSize: "0.875rem",
              fontFamily: "Consolas, Monaco, 'Courier New', monospace",
              fontWeight: 600,
              cursor: "pointer",
              outline: "none",
              transition: "all 0.2s",
            }}
          >
            Cancel
          </button>
        )}
      </div>
    </div>
  );
}

export default ScanControls;
