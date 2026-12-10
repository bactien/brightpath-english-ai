import { execSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const outDir = path.join(root, "website", "public", "app");

fs.rmSync(outDir, { recursive: true, force: true });
fs.mkdirSync(outDir, { recursive: true });

execSync("npx vite build", {
  cwd: root,
  stdio: "inherit",
  env: {
    ...process.env,
    VITE_BASE_PATH: "/app/",
    VITE_OUT_DIR: outDir,
  },
});

console.log(`Mobile PWA bundle written cleanly to ${outDir}`);

