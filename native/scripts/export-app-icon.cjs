#!/usr/bin/env node
// Build-time SVG export for the native app. The app itself uses the bundled files.
const fs = require('node:fs');
const path = require('node:path');
const sharp = require('sharp');
const folder = path.resolve(__dirname, '../../assets/app-icon');
const sizes = [16, 24, 32, 48, 64, 128, 256, 512, 1024];
const frames = sizes.filter(s => s <= 256);
const check = process.argv.includes('--check');

function emit(name, bytes) {
    const file = path.join(folder, name);
    if (!check) fs.writeFileSync(file, bytes);
    else if (!fs.readFileSync(file).equals(bytes)) throw new Error('Icon export differs: ' + name);
}

function chunk(tag, bytes) {
    const header = Buffer.alloc(8);
    header.write(tag);
    header.writeUInt32BE(bytes.length + 8, 4);
    return Buffer.concat([header, bytes]);
}

function icns(images) {
    const kinds = {icp4:16, icp5:32, icp6:64, ic07:128, ic08:256, ic09:512,
                   ic10:1024, ic11:32, ic12:64, ic13:256, ic14:512};
    const parts = Object.entries(kinds).map(([tag, size]) => chunk(tag, images[size]));
    return chunk('icns', Buffer.concat(parts));
}

function ico(images) {
    const header = Buffer.alloc(6 + frames.length * 16);
    header.writeUInt16LE(1, 2);
    header.writeUInt16LE(frames.length, 4);
    let offset = header.length;
    frames.forEach((size, i) => {
        const pos = 6 + 16 * i;
        // The ICO directory encodes 256px as zero.
        header[pos] = header[pos + 1] = size % 256;
        header.writeUInt16LE(1, pos + 4);
        header.writeUInt16LE(32, pos + 6);
        header.writeUInt32LE(images[size].length, pos + 8);
        header.writeUInt32LE(offset, pos + 12);
        offset += images[size].length;
    });
    return Buffer.concat([header, ...frames.map(s => images[s])]);
}

function render(size) {
    const filename = size <= 32 ? 'it-organizer-small.svg' : 'it-organizer.svg';
    return sharp(path.join(folder, filename)).resize(size, size);
}

async function preview(images) {
    const svg = ['<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="980" font-family="Helvetica, sans-serif">'];
    const layers = [];
    for (const [left, fill, fg, secondary] of [
        [0, '#F4F8F5', '#0F291E', '#415C4E'], [720, '#081410', '#EEF8F2', '#ABC5B6']
    ]) {
        svg.push('<rect width="720" height="980" x="' + left + '" fill="' + fill + '"/>');
        function label(x, y, text, size, color, weight = 400) {
            svg.push('<text x="' + (x+left) + '" y="' + y + '" font-size="' + size +
                '" font-weight="' + weight + '" fill="' + color + '">' + text + '</text>');
        }
        label(48, 76, 'IT-Organizer Pro', 38, fg, 700);
        label(48, 116, 'Serverregister', 21, secondary);
        layers.push({left: left + 184, top: 166, input: await render(352).png().toBuffer()});
        label(48, 600, 'Desktop-Größen in tatsächlicher Auflösung', 21, fg);
        let x = left + 48;
        for (const size of frames) {
            layers.push({left: x, top: 658 + (256 - size) / 2, input: images[size]});
            label(x - left + size / 2 - 7, 945, size, 16, secondary);
            x += size + 19;
        }
    }
    svg.push('</svg>');
    return sharp(Buffer.from(svg.join(''))).composite(layers).png().toBuffer();
}

async function main() {
    const images = {};
    for (const size of sizes) {
        images[size] = await render(size).ensureAlpha().png({compressionLevel: 9}).toBuffer();
        emit('icon-' + size + '.png', images[size]);
    }
    emit('it-organizer.icns', icns(images));
    emit('it-organizer.ico', ico(images));
    emit('preview.png', await preview(images));
    console.log(check ? 'Native icon exports verified.' : 'Native icon exports written.');
}

main().catch(error => { console.error(error); process.exitCode = 1; });
