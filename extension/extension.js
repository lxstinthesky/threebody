import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import Clutter from 'gi://Clutter';
import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import Cairo from 'cairo';

const SHM_PATH = '/dev/shm/threebody-shm.rgba';
const WIDTH = 1920;
const HEIGHT = 1080;
const FPS = 60;

export default class ThreebodyWallpaperExtension extends Extension {
    enable() {
        this._actor = new Clutter.Actor({
            width: global.stage.width,
            height: global.stage.height,
            x: 0, y: 0,
        });
        this._actor.set_reactive(false);

        this._canvas = new Clutter.Canvas();
        this._canvas.set_size(WIDTH, HEIGHT);
        this._bytes = null;

        this._canvas.connect('draw', (canvas, cr, width, height) => {
            if (!this._bytes || this._bytes.length < WIDTH * HEIGHT * 4) {
                cr.setSourceRGBA(0, 0, 0, 1);
                cr.paint();
                return true;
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
            return true;
        });

        this._actor.set_content(this._canvas);
        Main.layoutManager._backgroundGroup.add_child(this._actor);
        Main.layoutManager._backgroundGroup.set_child_below_sibling(this._actor, null);

        const interval = Math.floor(1000 / FPS);
        this._file = Gio.File.new_for_path(SHM_PATH);
        this._timeoutId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, interval, () => {
            try {
                let [ok, contents] = this._file.load_contents(null);
                if (ok && contents.length === WIDTH * HEIGHT * 4) {
                    this._bytes = contents;
                    this._canvas.invalidate();
                }
            } catch (e) {
                // SHM not yet ready
            }
            return GLib.SOURCE_CONTINUE;
        });
        log('[threebody] enabled, polling ' + SHM_PATH);
    }

    disable() {
        if (this._timeoutId) {
            GLib.Source.remove(this._timeoutId);
            this._timeoutId = 0;
        }
        if (this._actor) {
            this._actor.destroy();
            this._actor = null;
            this._canvas = null;
        }
        this._bytes = null;
        log('[threebody] disabled');
    }
}
