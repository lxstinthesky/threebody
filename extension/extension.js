import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import St from 'gi://St';
import Cairo from 'cairo';

const WIDTH = 1920;
const HEIGHT = 1080;
const FPS = 60;

function getShmPath() {
    // Must match Rust: XDG_RUNTIME_DIR/threebody-shm.rgba or /tmp fallback
    let dir = GLib.getenv('XDG_RUNTIME_DIR');
    if (!dir) dir = '/tmp';
    return dir + '/threebody-shm.rgba';
}

export default class ThreebodyWallpaperExtension extends Extension {
    enable() {
        const shmPath = getShmPath();
        log(`[threebody] enabling, SHM=${shmPath} stage=${global.stage.width}x${global.stage.height}`);

        this._actor = new Clutter.Actor({
            width: global.stage.width,
            height: global.stage.height,
            x: 0, y: 0,
        });
        this._actor.set_reactive(false);

        // St.DrawingArea is the GNOME 50 replacement for Clutter.Canvas (removed)
        this._drawingArea = new St.DrawingArea({
            width: WIDTH,
            height: HEIGHT,
        });
        // Make drawing area fill the actor
        this._drawingArea.set_size(global.stage.width, global.stage.height);

        this._actor.set_content(null);
        // Add DrawingArea as child that does the painting
        this._actor.add_child(this._drawingArea);

        this._bytes = null;
        this._file = Gio.File.new_for_path(shmPath);

        this._drawingArea.connect('repaint', (area) => {
            let cr = area.get_context();
            if (!this._bytes || this._bytes.length < WIDTH * HEIGHT * 4) {
                cr.setSourceRGBA(0, 0, 0, 1);
                cr.paint();
                cr.$dispose();
                return;
            }
            try {
                let bgra = new Uint8Array(this._bytes.length);
                for (let i = 0; i < this._bytes.length; i += 4) {
                    bgra[i] = this._bytes[i + 2];
                    bgra[i + 1] = this._bytes[i + 1];
                    bgra[i + 2] = this._bytes[i];
                    bgra[i + 3] = this._bytes[i + 3];
                }
                let surface = Cairo.ImageSurface.createForData(bgra, Cairo.Format.ARGB32, WIDTH, HEIGHT, WIDTH * 4);
                cr.save();
                let sx = global.stage.width / WIDTH;
                let sy = global.stage.height / HEIGHT;
                let s = Math.max(sx, sy);
                let tx = (global.stage.width - WIDTH * s) / 2;
                let ty = (global.stage.height - HEIGHT * s) / 2;
                cr.translate(tx, ty);
                cr.scale(s, s);
                cr.setSourceSurface(surface, 0, 0);
                cr.paint();
                cr.restore();
                surface.finish();
            } catch (e) {
                log(`[threebody] draw failed: ${e}`);
                cr.setSourceRGBA(0, 0, 0, 1);
                cr.paint();
            }
            cr.$dispose();
        });

        Main.layoutManager._backgroundGroup.add_child(this._actor);
        Main.layoutManager._backgroundGroup.set_child_below_sibling(this._actor, null);

        const interval = Math.floor(1000 / FPS);
        this._timeoutId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, interval, () => {
            try {
                let [ok, contents] = this._file.load_contents(null);
                if (ok && contents.length === WIDTH * HEIGHT * 4) {
                    this._bytes = contents;
                    this._drawingArea.queue_repaint();
                }
            } catch (e) {
                // SHM not yet ready - keep black
                // log(`[threebody] load failed: ${e}`);
            }
            return GLib.SOURCE_CONTINUE;
        });

        // Also repaint on stage resize
        this._stageAllocationId = global.stage.connect('notify::allocation', () => {
            this._actor.set_size(global.stage.width, global.stage.height);
            this._drawingArea.set_size(global.stage.width, global.stage.height);
            this._drawingArea.queue_repaint();
        });

        log('[threebody] enabled, polling ' + shmPath);
    }

    disable() {
        if (this._timeoutId) {
            GLib.Source.remove(this._timeoutId);
            this._timeoutId = 0;
        }
        if (this._stageAllocationId) {
            global.stage.disconnect(this._stageAllocationId);
            this._stageAllocationId = 0;
        }
        if (this._actor) {
            this._actor.destroy();
            this._actor = null;
            this._drawingArea = null;
        }
        this._bytes = null;
        log('[threebody] disabled');
    }
}
