import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

export interface PlatformChecks {
  npcap: boolean;
  firewallBlocks: boolean;
  elevated: boolean;
  subnet: string | null;
  loading: boolean;
}

export function usePlatformChecks(): PlatformChecks {
  const [checks, setChecks] = useState<PlatformChecks>({
    npcap: false,
    firewallBlocks: true,
    elevated: false,
    subnet: null,
    loading: true,
  });

  useEffect(() => {
    async function runChecks() {
      try {
        const [npcap, firewallBlocks, elevated, subnet] = await Promise.all([
          invoke<boolean>("check_npcap_installed"),
          invoke<boolean>("check_firewall_blocks_icmp"),
          invoke<boolean>("check_admin_privileges"),
          invoke<string>("get_local_subnet").catch(() => null),
        ]);

        setChecks({
          npcap,
          firewallBlocks,
          elevated,
          subnet,
          loading: false,
        });
      } catch (err) {
        console.error("Platform checks failed:", err);
        setChecks((prev) => ({ ...prev, loading: false }));
      }
    }

    runChecks();
  }, []);

  return checks;
}
