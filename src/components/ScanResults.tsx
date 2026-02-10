import { HostResult } from "../hooks/useScan";

const STATUS_OK = "#00ff41";
const BG_CARD = "#111";
const BORDER = "#222";
const TEXT_DIM = "#888";

interface ScanResultsProps {
  hosts: HostResult[];
  scanType: "ping" | "port" | null;
}

function ScanResults({ hosts, scanType }: ScanResultsProps) {
  if (hosts.length === 0) {
    return (
      <div
        style={{
          backgroundColor: BG_CARD,
          border: `1px solid ${BORDER}`,
          borderRadius: "4px",
          padding: "40px 20px",
          textAlign: "center",
          color: TEXT_DIM,
          fontSize: "0.875rem",
          fontFamily: "Consolas, Monaco, 'Courier New', monospace",
        }}
      >
        No results yet. Start a scan above.
      </div>
    );
  }

  const hostsWithOpenPorts = hosts.filter((h) => h.open_ports.length > 0).length;

  return (
    <div
      style={{
        backgroundColor: BG_CARD,
        border: `1px solid ${BORDER}`,
        borderRadius: "4px",
        overflow: "hidden",
      }}
    >
      {/* Table */}
      <div
        style={{
          maxHeight: "500px",
          overflowY: "auto",
        }}
      >
        <table
          style={{
            width: "100%",
            borderCollapse: "collapse",
            fontFamily: "Consolas, Monaco, 'Courier New', monospace",
            fontSize: "0.875rem",
          }}
        >
          <thead>
            <tr
              style={{
                backgroundColor: "#0d0d0d",
                borderBottom: `1px solid ${BORDER}`,
                position: "sticky",
                top: 0,
              }}
            >
              <th
                style={{
                  textAlign: "left",
                  padding: "12px 16px",
                  color: TEXT_DIM,
                  textTransform: "uppercase",
                  fontSize: "0.75rem",
                  letterSpacing: "0.5px",
                  fontWeight: 600,
                }}
              >
                IP Address
              </th>
              <th
                style={{
                  textAlign: "left",
                  padding: "12px 16px",
                  color: TEXT_DIM,
                  textTransform: "uppercase",
                  fontSize: "0.75rem",
                  letterSpacing: "0.5px",
                  fontWeight: 600,
                }}
              >
                Hostname
              </th>
              <th
                style={{
                  textAlign: "center",
                  padding: "12px 16px",
                  color: TEXT_DIM,
                  textTransform: "uppercase",
                  fontSize: "0.75rem",
                  letterSpacing: "0.5px",
                  fontWeight: 600,
                }}
              >
                Status
              </th>
              <th
                style={{
                  textAlign: "left",
                  padding: "12px 16px",
                  color: TEXT_DIM,
                  textTransform: "uppercase",
                  fontSize: "0.75rem",
                  letterSpacing: "0.5px",
                  fontWeight: 600,
                }}
              >
                Open Ports
              </th>
            </tr>
          </thead>
          <tbody>
            {hosts.map((host, index) => (
              <tr
                key={host.ip}
                style={{
                  backgroundColor: index % 2 === 0 ? BG_CARD : "#0d0d0d",
                  borderBottom: `1px solid ${BORDER}`,
                  transition: "background-color 0.2s",
                }}
                onMouseEnter={(e) => {
                  e.currentTarget.style.backgroundColor = "#1a1a1a";
                }}
                onMouseLeave={(e) => {
                  e.currentTarget.style.backgroundColor =
                    index % 2 === 0 ? BG_CARD : "#0d0d0d";
                }}
              >
                <td
                  style={{
                    padding: "12px 16px",
                    color: STATUS_OK,
                    fontFamily: "Consolas, Monaco, 'Courier New', monospace",
                  }}
                >
                  {host.ip}
                </td>
                <td
                  style={{
                    padding: "12px 16px",
                    color: "#e0e0e0",
                  }}
                >
                  {host.hostname || "-"}
                </td>
                <td
                  style={{
                    padding: "12px 16px",
                    textAlign: "center",
                  }}
                >
                  {host.is_alive && (
                    <div
                      style={{
                        width: "8px",
                        height: "8px",
                        borderRadius: "50%",
                        backgroundColor: STATUS_OK,
                        margin: "0 auto",
                        boxShadow: `0 0 8px ${STATUS_OK}`,
                      }}
                    />
                  )}
                </td>
                <td
                  style={{
                    padding: "12px 16px",
                    color: "#e0e0e0",
                    fontFamily: "Consolas, Monaco, 'Courier New', monospace",
                  }}
                >
                  {host.open_ports.length > 0
                    ? host.open_ports
                        .map((p) => `${p.port}/${p.service}`)
                        .join(", ")
                    : scanType === "port"
                    ? "None"
                    : "-"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {/* Summary Footer */}
      <div
        style={{
          padding: "12px 16px",
          backgroundColor: "#0d0d0d",
          borderTop: `1px solid ${BORDER}`,
          color: TEXT_DIM,
          fontSize: "0.875rem",
          fontFamily: "Consolas, Monaco, 'Courier New', monospace",
        }}
      >
        <span style={{ color: STATUS_OK }}>{hosts.length}</span> hosts found
        {scanType === "port" && (
          <>
            , <span style={{ color: STATUS_OK }}>{hostsWithOpenPorts}</span>{" "}
            with open ports
          </>
        )}
      </div>
    </div>
  );
}

export default ScanResults;
