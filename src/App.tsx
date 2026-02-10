import PlatformStatus from "./components/PlatformStatus";
import ScanControls from "./components/ScanControls";
import ScanProgress from "./components/ScanProgress";
import ScanResults from "./components/ScanResults";
import { usePlatformChecks } from "./hooks/usePlatformChecks";
import { useScan } from "./hooks/useScan";

function App() {
  const platformChecks = usePlatformChecks();
  const scan = useScan();

  return (
    <div
      style={{
        backgroundColor: "#0a0a0a",
        color: "#e0e0e0",
        fontFamily: "Consolas, Monaco, 'Courier New', monospace",
        minHeight: "100vh",
        padding: "24px",
      }}
    >
      <h1
        style={{
          color: "#00ff41",
          fontSize: "1.5rem",
          marginBottom: "24px",
          fontWeight: 600,
        }}
      >
        Agrus Scanner
      </h1>
      <PlatformStatus />
      <ScanControls
        onStartPingSweep={scan.startPingSweep}
        onStartPortScan={scan.startPortScan}
        onCancel={scan.cancelScan}
        isScanning={scan.isScanning}
        defaultSubnet={platformChecks.subnet}
      />
      <ScanProgress
        progress={scan.progress}
        isScanning={scan.isScanning}
        duration={scan.duration}
        scanType={scan.scanType}
      />
      <ScanResults hosts={scan.hosts} scanType={scan.scanType} />
    </div>
  );
}

export default App;
