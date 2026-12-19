const { execFileSync } = require('node:child_process');
const { copyFileSync } = require('node:fs');
const path = require('node:path');
execFileSync('cargo', ['build', '--locked', '--release', '--manifest-path', path.join(__dirname, 'Cargo.toml')], { stdio: 'inherit' });
const library = process.platform === 'win32' ? 'dimensional_config_node.dll' : process.platform === 'darwin' ? 'libdimensional_config_node.dylib' : 'libdimensional_config_node.so';
const target = process.env.CARGO_TARGET_DIR ? path.resolve(process.env.CARGO_TARGET_DIR) : path.join(__dirname, '..', '..', 'target');
copyFileSync(path.join(target, 'release', library), path.join(__dirname, 'dimensional_config_node.node'));
