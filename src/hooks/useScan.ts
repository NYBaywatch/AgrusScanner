import { useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";

export interface PortResult {
  port: number;
  service: string;
}

export interface HostResult {
  ip: string;
  hostname: string | null;
  open_ports: PortResult[];
  is_alive: boolean;
}

type ScanProgress =
  | { type: "Started"; total_hosts: number }
  | { type: "HostDiscovered"; ip: string; hostname: string | null }
  | { type: "HostScanned"; ip: string; hostname: string | null; open_ports: PortResult[] }
  | { type: "Progress"; scanned: number; total: number; percent: number }
  | { type: "Completed"; total_hosts: number; hosts_alive: number; duration_ms: number }
  | { type: "Cancelled"; scanned: number; total: number }
  | { type: "Error"; message: string };

interface ScanState {
  isScanning: boolean;
  progress: { scanned: number; total: number; percent: number } | null;
  hosts: HostResult[];
  error: string | null;
  duration: number | null; // ms
  scanType: "ping" | "port" | null;
}

export function useScan() {
  const [state, setState] = useState<ScanState>({
    isScanning: false,
    progress: null,
    hosts: [],
    error: null,
    duration: null,
    scanType: null,
  });

  const startPingSweep = async (config: {
    range: string;
    timeoutMs: number;
    concurrency: number;
  }) => {
    // Clear previous results and set scanning state
    setState({
      isScanning: true,
      progress: null,
      hosts: [],
      error: null,
      duration: null,
      scanType: "ping",
    });

    try {
      const channel = new Channel<ScanProgress>();

      channel.onmessage = (msg: ScanProgress) => {
        switch (msg.type) {
          case "Started":
            setState((prev) => ({
              ...prev,
              progress: { scanned: 0, total: msg.total_hosts, percent: 0 },
            }));
            break;

          case "HostDiscovered":
            setState((prev) => ({
              ...prev,
              hosts: [
                ...prev.hosts,
                {
                  ip: msg.ip,
                  hostname: msg.hostname,
                  is_alive: true,
                  open_ports: [],
                },
              ],
            }));
            break;

          case "Progress":
            setState((prev) => ({
              ...prev,
              progress: {
                scanned: msg.scanned,
                total: msg.total,
                percent: msg.percent,
              },
            }));
            break;

          case "Completed":
            setState((prev) => ({
              ...prev,
              isScanning: false,
              duration: msg.duration_ms,
            }));
            break;

          case "Cancelled":
            setState((prev) => ({
              ...prev,
              isScanning: false,
            }));
            break;

          case "Error":
            setState((prev) => ({
              ...prev,
              error: msg.message,
              isScanning: false,
            }));
            break;
        }
      };

      await invoke("start_ping_sweep", {
        range: config.range,
        timeoutMs: config.timeoutMs,
        concurrency: config.concurrency,
        onProgress: channel,
      });
    } catch (err) {
      setState((prev) => ({
        ...prev,
        error: err instanceof Error ? err.message : String(err),
        isScanning: false,
      }));
    }
  };

  const startPortScan = async (config: {
    range: string;
    portPreset: string;
    customPorts?: string;
    timeoutMs: number;
    concurrency: number;
  }) => {
    // Clear previous results and set scanning state
    setState({
      isScanning: true,
      progress: null,
      hosts: [],
      error: null,
      duration: null,
      scanType: "port",
    });

    try {
      const channel = new Channel<ScanProgress>();

      channel.onmessage = (msg: ScanProgress) => {
        switch (msg.type) {
          case "Started":
            setState((prev) => ({
              ...prev,
              progress: { scanned: 0, total: msg.total_hosts, percent: 0 },
            }));
            break;

          case "HostScanned":
            setState((prev) => {
              // Upsert logic: update if exists, otherwise add
              const existingIndex = prev.hosts.findIndex((h) => h.ip === msg.ip);
              if (existingIndex !== -1) {
                const updated = [...prev.hosts];
                updated[existingIndex] = {
                  ...updated[existingIndex],
                  hostname: msg.hostname,
                  open_ports: msg.open_ports,
                };
                return { ...prev, hosts: updated };
              } else {
                return {
                  ...prev,
                  hosts: [
                    ...prev.hosts,
                    {
                      ip: msg.ip,
                      hostname: msg.hostname,
                      is_alive: true,
                      open_ports: msg.open_ports,
                    },
                  ],
                };
              }
            });
            break;

          case "Progress":
            setState((prev) => ({
              ...prev,
              progress: {
                scanned: msg.scanned,
                total: msg.total,
                percent: msg.percent,
              },
            }));
            break;

          case "Completed":
            setState((prev) => ({
              ...prev,
              isScanning: false,
              duration: msg.duration_ms,
            }));
            break;

          case "Cancelled":
            setState((prev) => ({
              ...prev,
              isScanning: false,
            }));
            break;

          case "Error":
            setState((prev) => ({
              ...prev,
              error: msg.message,
              isScanning: false,
            }));
            break;
        }
      };

      await invoke("start_port_scan", {
        range: config.range,
        portPreset: config.portPreset,
        customPorts: config.customPorts,
        timeoutMs: config.timeoutMs,
        concurrency: config.concurrency,
        onProgress: channel,
      });
    } catch (err) {
      setState((prev) => ({
        ...prev,
        error: err instanceof Error ? err.message : String(err),
        isScanning: false,
      }));
    }
  };

  const cancelScan = () => {
    invoke("cancel_scan").catch(() => {
      // Silently catch errors
    });
  };

  return {
    ...state,
    startPingSweep,
    startPortScan,
    cancelScan,
  };
}
