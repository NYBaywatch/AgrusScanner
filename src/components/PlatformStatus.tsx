import { usePlatformChecks } from "../hooks/usePlatformChecks";

const STATUS_OK = "#00ff41";
const STATUS_WARN = "#ff6b35";
const STATUS_ERR = "#ff3333";
const TEXT_DIM = "#888";
const BG_CARD = "#111";
const BORDER = "#222";

function StatusIcon({ ok }: { ok: boolean }) {
  return (
    <span
      style={{
        display: "inline-block",
        width: 10,
        height: 10,
        borderRadius: "50%",
        backgroundColor: ok ? STATUS_OK : STATUS_ERR,
        marginRight: 8,
        flexShrink: 0,
      }}
    />
  );
}

function Card({
  title,
  ok,
  children,
}: {
  title: string;
  ok: boolean;
  children?: React.ReactNode;
}) {
  return (
    <div
      style={{
        backgroundColor: BG_CARD,
        border: `1px solid ${ok ? "#1a3a1a" : "#3a1a1a"}`,
        borderRadius: 6,
        padding: "14px 16px",
        marginBottom: 10,
      }}
    >
      <div
        style={{
          display: "flex",
          alignItems: "center",
          marginBottom: ok ? 0 : 8,
        }}
      >
        <StatusIcon ok={ok} />
        <span style={{ fontWeight: 600, fontSize: "0.9rem" }}>{title}</span>
        <span
          style={{
            marginLeft: "auto",
            fontSize: "0.75rem",
            color: ok ? STATUS_OK : STATUS_WARN,
          }}
        >
          {ok ? "PASS" : "ACTION NEEDED"}
        </span>
      </div>
      {!ok && children && (
        <div
          style={{
            fontSize: "0.8rem",
            color: TEXT_DIM,
            paddingLeft: 18,
            lineHeight: 1.5,
          }}
        >
          {children}
        </div>
      )}
    </div>
  );
}

export default function PlatformStatus() {
  const checks = usePlatformChecks();

  if (checks.loading) {
    return (
      <div style={{ color: STATUS_OK, fontSize: "0.85rem" }}>
        <span style={{ opacity: 0.7 }}>Running platform checks...</span>
      </div>
    );
  }

  return (
    <div>
      <h2
        style={{
          fontSize: "0.85rem",
          color: TEXT_DIM,
          textTransform: "uppercase",
          letterSpacing: "0.1em",
          marginBottom: 12,
          borderBottom: `1px solid ${BORDER}`,
          paddingBottom: 8,
        }}
      >
        Platform Status
      </h2>

      <Card title="Npcap Driver" ok={checks.npcap}>
        <p>
          Npcap is required for raw socket access and network scanning.
        </p>
        <p style={{ marginTop: 4 }}>
          Download and install from{" "}
          <a
            href="https://npcap.com/"
            target="_blank"
            rel="noopener noreferrer"
            style={{ color: STATUS_OK, textDecoration: "underline" }}
          >
            https://npcap.com/
          </a>
        </p>
        <p style={{ marginTop: 4, color: "#666" }}>
          Restart this application after installation.
        </p>
      </Card>

      <Card title="Windows Firewall (ICMP)" ok={!checks.firewallBlocks}>
        <p>
          Windows Firewall is blocking ICMP Echo Requests. Ping sweep will not
          receive responses.
        </p>
        <p style={{ marginTop: 4 }}>
          Enable ICMP with PowerShell (run as admin):
        </p>
        <code
          style={{
            display: "block",
            backgroundColor: "#0a0a0a",
            border: `1px solid ${BORDER}`,
            padding: "6px 10px",
            marginTop: 4,
            borderRadius: 4,
            fontSize: "0.75rem",
            color: STATUS_OK,
            wordBreak: "break-all",
          }}
        >
          Set-NetFirewallRule -DisplayName "File and Printer Sharing (Echo
          Request - ICMPv4-In)" -Enabled True
        </code>
        <p style={{ marginTop: 4, color: "#666" }}>
          Or open Windows Security &gt; Firewall &gt; Advanced Settings and
          enable the ICMP inbound rule.
        </p>
      </Card>

      <Card title="Admin Privileges" ok={checks.elevated}>
        <p>
          ICMP operations require administrator privileges on Windows.
        </p>
        <p style={{ marginTop: 4 }}>
          Close the application, right-click the executable, and select
          "Run as administrator".
        </p>
      </Card>

      <Card title="Network Subnet" ok={checks.subnet !== null}>
        {checks.subnet === null && (
          <p>
            Could not auto-detect local subnet. You can enter an IP range
            manually when scanning.
          </p>
        )}
      </Card>

      {checks.subnet && (
        <div
          style={{
            marginTop: 14,
            backgroundColor: BG_CARD,
            border: `1px solid ${BORDER}`,
            borderRadius: 6,
            padding: "12px 16px",
          }}
        >
          <label
            style={{
              fontSize: "0.75rem",
              color: TEXT_DIM,
              textTransform: "uppercase",
              letterSpacing: "0.05em",
            }}
          >
            Detected Subnet
          </label>
          <div
            style={{
              marginTop: 4,
              fontFamily: "Consolas, Monaco, monospace",
              fontSize: "1.1rem",
              color: STATUS_OK,
            }}
          >
            {checks.subnet}
          </div>
        </div>
      )}
    </div>
  );
}
