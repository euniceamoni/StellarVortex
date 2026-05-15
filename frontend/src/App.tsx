import React, { useState } from "react";
import { deposit, claim, getPoolSize } from "./lib/vortex";

export default function App() {
  const [amount, setAmount] = useState("");
  const [status, setStatus] = useState<string | null>(null);

  async function handleDeposit() {
    if (!amount) return;
    setStatus("Depositing...");
    try {
      await deposit(BigInt(amount));
      setStatus("✅ Deposited. Wait for the next batch (~100 ledgers).");
    } catch (e: any) {
      setStatus(`❌ ${e.message}`);
    }
  }

  async function handleClaim() {
    setStatus("Claiming...");
    try {
      const payout = await claim();
      setStatus(`✅ Claimed ${payout} tokens.`);
    } catch (e: any) {
      setStatus(`❌ ${e.message}`);
    }
  }

  return (
    <main style={{ fontFamily: "sans-serif", maxWidth: 480, margin: "60px auto", padding: "0 16px" }}>
      <h1>🌪️ StellarVortex</h1>
      <p>Privacy-lite batch trading on the Stellar DEX.</p>

      <section>
        <h2>Deposit USDC</h2>
        <input
          type="number"
          placeholder="Amount (stroops)"
          value={amount}
          onChange={(e) => setAmount(e.target.value)}
          style={{ width: "100%", padding: 8, marginBottom: 8 }}
        />
        <button onClick={handleDeposit} style={{ width: "100%", padding: 10 }}>
          Deposit
        </button>
      </section>

      <section style={{ marginTop: 32 }}>
        <h2>Claim Output</h2>
        <button onClick={handleClaim} style={{ width: "100%", padding: 10 }}>
          Claim My Share
        </button>
      </section>

      {status && <p style={{ marginTop: 24, color: "#555" }}>{status}</p>}
    </main>
  );
}
