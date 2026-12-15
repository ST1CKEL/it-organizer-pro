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
    // All type is rendered from the repository's OFL-licensed Red Hat Text files.
    const layers = [];
    async function label(value, cx, cy, size, bold, color) {
        const fontfile = path.join(folder, '../fonts/RedHatText-' + (bold ? 'Bold' : 'Regular') + '.otf');
        const {data, info} = await sharp({text:{
            text: '<span foreground="' + color + '">' + value + '</span>',
            font: 'Red Hat Text ' + (bold ? 'Bold ' : '') + size, fontfile, rgba: true, dpi: 72,
        }}).png().toBuffer({resolveWithObject:true});
        layers.push({input: data, left: Math.round(cx - info.width / 2), top: Math.round(cy - info.height / 2)});
    }
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="600">
        <defs>
          <radialGradient id="glow" cx=".5" cy=".4" r=".7">
            <stop stop-color="#104c39"/><stop offset="1" stop-color="#071f1a"/>
          </radialGradient>
          <g id="circuit" fill="none" stroke="#52efab" stroke-width="1.5">
            <path opacity=".24" d="M0 164H64L140 240H180M0 218H72L124 270H164M0 329H88L132 285M105 180L130 205H196"/>
            <g fill="#52efab" stroke="none" opacity=".72">
              <circle cx="64" cy="164" r="3"/><circle cx="72" cy="218" r="3"/>
              <circle cx="132" cy="285" r="3"/><circle cx="105" cy="180" r="3"/>
            </g>
          </g>
        </defs>
        <rect width="600" height="600" fill="url(#glow)"/>
        <use href="#circuit"/><use href="#circuit" transform="translate(600 500) rotate(180)"/>
        <rect x="600" width="600" height="600" fill="#f3f8f6"/>
        <path d="M652 358H1148" stroke="#ceddd5"/>
    </svg>`;
    layers.push({input:await render(336).png().toBuffer(),left:132,top:82});
    await label('IT-Organizer Pro', 300, 484, 46, true, '#f4fff9');
    layers.push({input:images[256],left:772,top:50});
    const small = frames.filter(size => size < 256).reverse();
    const widths = small.map(s => Math.max(s + 26, 64));
    let x = 900 - widths.reduce((a, b) => a + b) / 2;
    for (const [i, size] of small.entries()) {
        const cx = x + widths[i] / 2;
        layers.push({input:images[size],left:cx - size / 2,top:453 - size / 2});
        await label(String(size), cx, 546, 17, false, '#45645a');
        x += widths[i];
    }
    return sharp(Buffer.from(svg)).composite(layers).png().toBuffer();
}

// The Classic packages use the same masters, including the optical small-size variant.
async function exportClassic(images) {
    const prefix = '../../classic/src-tauri/icons/';
    const write = (name, data) => emit(prefix + name, data);
    write('icon.svg', fs.readFileSync(path.join(folder, 'it-organizer.svg')));
    write('icon.ico', ico(images));
    write('icon.icns', icns(images));
    const png = image => image.png({compressionLevel: 9}).toBuffer();
    const raster = size => images[size] || png(render(size).ensureAlpha());
    for (const size of [32, 64, 128]) write(size + 'x' + size + '.png', images[size]);
    write('128x128@2x.png', images[256]);
    write('icon.png', images[512]);
    write('StoreLogo.png', await raster(50));
    for (const size of [30, 44, 71, 89, 107, 142, 150, 284, 310]) {
        write('Square' + size + 'x' + size + 'Logo.png', await raster(size));
    }
    const background = '#080b0f';
    for (const [density, scale] of Object.entries({mdpi:1, hdpi:1.5, xhdpi:2, xxhdpi:3, xxxhdpi:4})) {
        const name = 'android/mipmap-' + density + '/ic_launcher';
        const icon = await raster(48 * scale);
        write(name + '.png', icon);
        write(name + '_round.png', icon);
        // Keep the entire monogram inside the adaptive icon safe area.
        const margin = 22 * scale;
        write(name + '_foreground.png', await png(render(64 * scale).extend({
            top:margin, bottom:margin, left:margin, right:margin, background:'#00000000'
        })));
    }
    for (const [points, scales] of [[20,[1,2,3]], [29,[1,2,3]], [40,[1,2,3]], [60,[2,3]], [76,[1,2]], [83.5,[2]], [512,[2]]]) {
        for (const scale of scales) {
            const name = 'ios/AppIcon-' + (points === 512 ? points : points + 'x' + points) + '@' + scale + 'x';
            const image = await png(render(points * scale).flatten({background}));
            write(name + '.png', image);
            if (scale === 2 && points <= 40) write(name + '-1.png', image);
        }
    }
}

async function main() {
    const images = {};
    for (const size of sizes) {
        images[size] = await render(size).ensureAlpha().png({compressionLevel: 9}).toBuffer();
        emit('icon-' + size + '.png', images[size]);
    }
    emit('../../pages/assets/app-icon.png', images[128]);
    emit('workspace.png', await sharp(path.join(folder, 'workspace.svg')).png({compressionLevel:9}).toBuffer());
    emit('it-organizer.icns', icns(images));
    emit('it-organizer.ico', ico(images));
    await exportClassic(images);
    emit('preview.png', await preview(images));
    console.log(check ? 'Product icon exports verified.' : 'Product icon exports written.');
}

main().catch(error => { console.error(error); process.exitCode = 1; });
