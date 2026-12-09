export const RELEASE_CONFIG = {
  appName: "BrightPath English AI",
  version: "1.0.0",
  githubOwner: "bactien",
  githubRepo: "brightpath-english-ai",
  releaseTag: "v1.0.0",
  setupAssetName: "BrightPath-English-AI-1.0.0-Windows-Setup.exe",
  portableAssetName: "BrightPath-English-AI-1.0.0-Windows-Portable.zip",
  checksumAssetName: "SHA256SUMS.txt",
};

export function getRepoUrl(): string {
  return `https://github.com/${RELEASE_CONFIG.githubOwner}/${RELEASE_CONFIG.githubRepo}`;
}

export function getReleasesUrl(): string {
  return `${getRepoUrl()}/releases/tag/${RELEASE_CONFIG.releaseTag}`;
}

export function getSetupDownloadUrl(): string {
  return `${getRepoUrl()}/releases/download/${RELEASE_CONFIG.releaseTag}/${RELEASE_CONFIG.setupAssetName}`;
}

export function getPortableDownloadUrl(): string {
  return `${getRepoUrl()}/releases/download/${RELEASE_CONFIG.releaseTag}/${RELEASE_CONFIG.portableAssetName}`;
}

export function getChecksumUrl(): string {
  return `${getRepoUrl()}/releases/download/${RELEASE_CONFIG.releaseTag}/${RELEASE_CONFIG.checksumAssetName}`;
}

