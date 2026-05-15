import {
  Contract,
  Networks,
  TransactionBuilder,
  BASE_FEE,
  SorobanRpc,
  Keypair,
  nativeToScVal,
  Address,
} from "@stellar/stellar-sdk";

const RPC_URL = import.meta.env.VITE_RPC_URL ?? "https://soroban-testnet.stellar.org";
const CONTRACT_ID = import.meta.env.VITE_CONTRACT_ID ?? "";
const NETWORK_PASSPHRASE = import.meta.env.VITE_NETWORK_PASSPHRASE ?? Networks.TESTNET;

const server = new SorobanRpc.Server(RPC_URL);

// Returns the keypair from the browser wallet (stub — replace with Freighter integration)
function getKeypair(): Keypair {
  const secret = (window as any).__VORTEX_SECRET__;
  if (!secret) throw new Error("No wallet connected. Set window.__VORTEX_SECRET__ for dev.");
  return Keypair.fromSecret(secret);
}

async function invoke(method: string, args: any[]) {
  const kp = getKeypair();
  const account = await server.getAccount(kp.publicKey());
  const contract = new Contract(CONTRACT_ID);

  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call(method, ...args))
    .setTimeout(30)
    .build();

  const prepared = await server.prepareTransaction(tx);
  prepared.sign(kp);

  const result = await server.sendTransaction(prepared);
  return result;
}

export async function deposit(amount: bigint) {
  const kp = getKeypair();
  return invoke("deposit", [
    new Address(kp.publicKey()).toScVal(),
    nativeToScVal(amount, { type: "i128" }),
  ]);
}

export async function claim(): Promise<bigint> {
  const kp = getKeypair();
  const assetOut = import.meta.env.VITE_ASSET_OUT ?? "";
  const result = await invoke("claim", [
    new Address(kp.publicKey()).toScVal(),
    new Address(assetOut).toScVal(),
  ]);
  return BigInt((result as any).returnValue?.value ?? 0);
}

export async function getPoolSize(): Promise<bigint> {
  const account = await server.getAccount(Keypair.random().publicKey()).catch(() => null);
  if (!account) return 0n;
  const contract = new Contract(CONTRACT_ID);
  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call("pool_size"))
    .setTimeout(30)
    .build();
  const sim = await server.simulateTransaction(tx);
  return BigInt((sim as any).result?.retval?.value ?? 0);
}
