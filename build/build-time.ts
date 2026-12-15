import fs from 'node:fs';
import path from 'node:path';

const pkgPath = path.resolve('./src/build.json');
const pkg = (() => {
  try {
    return JSON.parse(fs.readFileSync(pkgPath, 'utf-8'));
  } catch {
    return {}
  }
})();

const now = (() => {
  const emulatedTime = Date.now() + 1000 * 60 * 60 * 8;
  return new Date(emulatedTime);
})();
const year = now.getUTCFullYear() - 2000;
const month = String(now.getUTCMonth() + 1).padStart(2, '0');
const day = String(now.getUTCDate()).padStart(2, '0');
const datePrefix = `${year}.${month}${day}`;

const currentVersion = pkg.version || '';
let nextVersion = datePrefix;

if (currentVersion.startsWith(datePrefix)) {
  const parts = currentVersion.split('.');
  const micro = parts[2] ? parseInt(parts[2], 10) : 0;
  nextVersion = `${datePrefix}.${micro}`;
} else {
  nextVersion = `${datePrefix}.0`;
}

if (pkg.version !== nextVersion) {
  pkg.version = nextVersion;
  fs.writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + '\n', 'utf-8');
  console.log(`Updated version to CalVer: ${nextVersion}`);
}