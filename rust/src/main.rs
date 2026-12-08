#![windows_subsystem = "windows"]
//! MotionConverter: MMD dance (.vmd) -> MHW hunter gesture. Window by default; command-line checks with -- options.
mod bytes; mod bc7; mod tex; mod model; mod convert; mod faces; mod sound; mod gui; mod lmt; mod zipw; mod math; mod pmx; mod retarget; mod sjis; mod skel; mod vmd;
use serde_json::json;

fn app_dir() -> std::path::PathBuf {
    if let Ok(v) = std::env::var("MOTIONCONVERTER_HOME") { if !v.is_empty() { return v.into(); } }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or(".".into())
}
static ICON_PNG: &[u8] = include_bytes!("app_icon.png");
#[link(name = "kernel32")]
extern "system" { fn AttachConsole(pid: u32) -> i32; }

fn window(a: &[String]) {
    let get = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let shot = get("--shot").map(std::path::PathBuf::from);
    let files: Vec<std::path::PathBuf> = a.iter().skip(1).filter(|x| !x.starts_with("--") && std::path::Path::new(x).exists() && Some(x.as_str()) != get("--shot").as_deref() && Some(x.as_str()) != get("--model").as_deref() && Some(x.as_str()) != get("--sound").as_deref()).map(Into::into).collect();
    let slot = get("--slot").and_then(|x| x.parse().ok());
    let time: Option<f64> = get("--time").and_then(|x| x.parse().ok());
    let yaw: Option<f32> = get("--yaw").and_then(|x| x.parse().ok());
    let model = get("--model");
    let view: Option<u8> = get("--view").and_then(|x| x.parse().ok());
    let closeup = a.iter().any(|x| x == "--closeup");
    let zoom: Option<f32> = get("--zoom").and_then(|x| x.parse().ok());
    let sound = get("--sound"); let sound_at: f64 = get("--sound-at").and_then(|x| x.parse().ok()).unwrap_or(1.0);
    let shot_zip = a.iter().any(|x| x == "--zip");
    let icon = image::load_from_memory(ICON_PNG).unwrap().to_rgba8();
    let mut vp = eframe::egui::ViewportBuilder::default();
    if shot.is_some() { vp = vp.with_position([-20000.0, 0.0]).with_taskbar(false).with_active(false); }
    let opts = eframe::NativeOptions {
        viewport: vp.with_title("MHW Motion Converter").with_inner_size([1300.0, 880.0]).with_min_inner_size([1100.0, 760.0])
            .with_icon(std::sync::Arc::new(eframe::egui::IconData { width: icon.width(), height: icon.height(), rgba: icon.into_raw() })),
        centered: shot.is_none(), ..Default::default()
    };
    let _ = eframe::run_native("MHW Motion Converter", opts, Box::new(move |cc| {
        let mut app = gui::App::new(cc, app_dir(), shot, shot_zip, files, slot);
        if let Some(t) = time { gui::set_time(&mut app, t); }
        if let Some(y) = yaw { gui::set_yaw(&mut app, y); }
        if let Some(m) = &model { gui::set_model_cli(&mut app, std::path::Path::new(m)); }
        if let Some(v) = view { gui::set_view(&mut app, v); }
        if closeup { gui::set_closeup(&mut app); }
        if let Some(z) = zoom { gui::set_zoom(&mut app, z); }
        if let Some(sp) = &sound { gui::add_sound_cli(&mut app, std::path::Path::new(sp), (sound_at * 60.0) as u32); }
        Ok(Box::new(app))
    }));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cli = a.get(1).map(|s| s.starts_with("--") && !["--shot", "--slot", "--time", "--zip", "--yaw", "--model", "--view"].contains(&s.as_str())).unwrap_or(false);
    if !cli { window(&a); return; }
    unsafe { AttachConsole(u32::MAX); }
    let r = |p: &str| std::fs::read(p).unwrap_or_else(|e| panic!("{}: {}", p, e));
    match a.get(1).map(|s| s.as_str()) {
        Some("--play-sound") => { // test: play a sound file through the app's player for 2 s
            let c = sound::load(std::path::Path::new(&a[2])).unwrap();
            let m = sound::mix(&[(c, 30)], 0.0, 150.0);
            let peak = m.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
            let o = sound::Out::play(m); println!("player open: {}  peak {}", o.is_some(), peak);
            std::thread::sleep(std::time::Duration::from_millis(2200)); drop(o); println!("stopped");
        }
        Some("--list-lmt") => {
            let l = lmt::Lmt::read(r(&a[2])).unwrap();
            for i in 0..l.offsets.len() {
                match l.entry(i) { Ok(Some(e)) => println!("{} frames {} loop {} timl {:x} tracks {}", i, e.frames, e.loop_frame, e.timl, e.tracks.len()), _ => println!("{} -", i) }
            }
        }
        Some("--dump-lmt") => {
            let l = lmt::Lmt::read(r(&a[2])).unwrap();
            let e = l.entry(a[3].parse().unwrap()).unwrap().unwrap();
            let tr: Vec<_> = e.tracks.iter().map(|t| json!({"type": t.btype, "usage": t.usage, "bone": t.bone, "keys": t.keys.iter().map(|k| json!([k.0, k.1])).collect::<Vec<_>>()})).collect();
            println!("{}", json!({"frames": e.frames, "loop": e.loop_frame, "timl": e.timl, "tracks": tr}));
        }
        Some("--roundtrip") => {
            // decode an entry, sample every 2 frames, write it into another slot with our writer, read back, report the largest differences
            let l = lmt::Lmt::read(r(&a[2])).unwrap();
            let (src, slot): (usize, usize) = (a[3].parse().unwrap(), a[4].parse().unwrap());
            let e = l.entry(src).unwrap().unwrap();
            let n = (e.frames / 2 + 1) as usize;
            let outs: Vec<lmt::Out> = e.tracks.iter().filter(|t| t.bone >= 0 && t.usage <= 1).map(|t| {
                if t.usage == 0 { lmt::Out::Rot(t.bone, (0..n).map(|i| lmt::sample_q(&t.keys, (2 * i) as f64)).collect()) }
                else { lmt::Out::Pos(t.bone, (0..n).map(|i| lmt::sample_v(&t.keys, (2 * i) as f64)).collect()) }
            }).collect();
            let out = lmt::add_entry(&l, slot, slot, e.frames, e.loop_frame, 2, &outs, &[]).unwrap();
            let l2 = lmt::Lmt::read(out.clone()).unwrap();
            let e2 = l2.entry(slot).unwrap().unwrap();
            let (mut rmax, mut pmax) = (0f64, 0f64);
            for (t, t2) in e.tracks.iter().filter(|t| t.bone >= 0 && t.usage <= 1).zip(&e2.tracks) {
                assert_eq!((t.bone, t.usage), (t2.bone, t2.usage));
                for i in 0..n {
                    let f = (2 * i) as f64;
                    if t.usage == 0 { let (q1, q2) = (lmt::sample_q(&t.keys, f), lmt::sample_q(&t2.keys, f)); rmax = rmax.max(2.0 * q1.dot(q2).abs().min(1.0).acos().to_degrees()); }
                    else { let (p1, p2) = (lmt::sample_v(&t.keys, f), lmt::sample_v(&t2.keys, f)); pmax = pmax.max(math::len(math::sub(p1, p2))); }
                }
            }
            // every other entry unchanged
            let mut same = 0; let mut diff = 0;
            for i in 0..l.offsets.len() { if i == slot { continue; } if l.offsets[i] == l2.offsets[i] { same += 1; } else { diff += 1; } }
            println!("entry {} -> slot {}: {} tracks, largest rotation diff {:.4} deg, translation diff {:.5}; other offsets same {} diff {}; old bytes kept {}; size {} -> {}",
                src, slot, e2.tracks.len(), rmax, pmax, same, diff, out[..l.data.len()].iter().zip(&l.data).enumerate().all(|(i, (x, y))| x == y || (0x10 + 8 * slot..0x18 + 8 * slot).contains(&i)), l.data.len(), out.len());
            if let Some(p) = a.get(5) { std::fs::write(p, &out).unwrap(); }
        }
        Some("--vmd-info") => {
            let v = vmd::read(&r(&a[2])).unwrap();
            println!("model {} | last frame {} | bones {} | morphs {} | ik keys {}", v.model, v.last_frame, v.bones.len(), v.morphs.len(), v.ik.len());
            for (n, k) in &v.bones { print!("{}:{} ", n, k.len()); } println!();
            for (n, k) in &v.morphs { print!("{}:{} ", n, k.len()); } println!();
            if let Some(k) = v.ik.first() { println!("first ik key frame {} {:?}", k.0, k.1); }
        }
        Some("--pmx-info") => {
            let p = pmx::read(&r(&a[2])).unwrap();
            println!("model {} bones {}", p.name, p.bones.len());
            for (i, b) in p.bones.iter().enumerate() {
                println!("{} {} pos [{:.3},{:.3},{:.3}] parent {:?} layer {} flags {:04x} grant {:?} ik {}", i, b.name, b.pos[0], b.pos[1], b.pos[2], b.parent, b.layer, b.flags, b.grant,
                    b.ik.as_ref().map(|k| format!("target {} loops {} lim {:.3} links {:?}", k.target, k.loops, k.limit_angle, k.links.iter().map(|l| (l.bone, l.limit.is_some())).collect::<Vec<_>>())).unwrap_or_default());
            }
        }
        Some("--skel-builtin") => {
            for (i, b) in skel::builtin().iter().enumerate() { println!("{} {} {} {} {} {}", i, b.id, b.parent.map(|x| x as i64).unwrap_or(-1), b.off[0], b.off[1], b.off[2]); }
        }
        Some("--skel") => {
            for (i, b) in skel::read_mod3(&r(&a[2])).unwrap().iter().enumerate() { println!("{} id {} parent {:?} off {:?}", i, b.id, b.parent, b.off); }
        }
        Some("--check") => {
            // --check vmd pmx mod3 lmt entry offset [step]: our retarget vs a golden gesture, per bone angle differences
            let v = vmd::read(&r(&a[2])).unwrap();
            let m = retarget::Mmd::new(pmx::read(&r(&a[3])).unwrap());
            let h = retarget::Hunter::new(skel::read_mod3(&r(&a[4])).unwrap(), &m).unwrap();
            let l = lmt::Lmt::read(r(&a[5])).unwrap();
            let e = l.entry(a[6].parse().unwrap()).unwrap().unwrap();
            let off: f64 = a[7].parse().unwrap();
            let step: usize = a.get(8).map(|x| x.parse().unwrap()).unwrap_or(10);
            let bd = retarget::Bound::new(&m, &v);
            let mut stats: std::collections::BTreeMap<i32, (f64, f64, usize)> = Default::default();
            let (mut rsum, mut rmax, mut nf) = (0f64, 0f64, 0usize);
            let mut k = 0usize;
            let mut ikstat: std::collections::BTreeMap<i32, (f64, f64, usize)> = Default::default();
            while (2 * k) as u32 <= e.frames {
                let p = m.pose(&bd, k as f64 + off);
                let hp = h.pose(&m, &p);
                for t in &e.tracks {
                    if t.usage == 0 && t.bone > 0 && t.bone < 247 {
                        if let Some(i) = h.index_of(t.bone) {
                            let g = lmt::sample_q(&t.keys, (2 * k) as f64);
                            let d = 2.0 * g.dot(hp.lr[i]).abs().min(1.0).acos().to_degrees();
                            if std::env::var("MC_FRAME").map(|x| x == k.to_string()).unwrap_or(false) && t.bone < 31 { println!("   frame {} bone {} diff {:.1} golden {:?} ours {:?}", k, t.bone, d, g, hp.lr[i]); }
                            let s = stats.entry(t.bone).or_insert((0.0, 0.0, 0)); s.0 += d; s.1 = s.1.max(d); s.2 += 1;
                        }
                    }
                    if t.usage == 1 && t.bone == 0 {
                        let g = lmt::sample_v(&t.keys, (2 * k) as f64);
                        let d = math::len(math::sub(g, hp.root)); rsum += d; rmax = rmax.max(d); nf += 1;
                        if k == 0 || k == 1000 { println!("frame {} root golden {:?} ours {:?}", k, g, hp.root); }
                    }
                }
                {
                    // IK helper bones: golden translation vs our hunter FK (249/250 ankles world, 252 head world, 248/247 palms in spine-2 space)
                    let sp = h.index_of(2).unwrap();
                    for (ikb, src) in [(249, 20), (250, 16), (252, 4), (248, 40), (247, 57)] {
                        if let Some(t) = e.tracks.iter().find(|t| t.usage == 1 && t.bone == ikb) {
                            let g = lmt::sample_v(&t.keys, (2 * k) as f64);
                            let i = h.index_of(src).unwrap();
                            let o = if ikb >= 249 { hp.wp[i] } else { hp.wr[sp].conj().rot(math::sub(hp.wp[i], hp.wp[sp])) };
                            let s = ikstat.entry(ikb).or_insert((0.0, 0.0, 0)); let d = math::len(math::sub(g, o)); s.0 += d; s.1 = s.1.max(d); s.2 += 1;
                        }
                    }
                }
                if k % 500 == 0 {
                    // world foot direction (ankle -> toe), golden vs ours vs the MMD solve itself
                    let gw = |bi: usize| { let mut q = math::QI; let mut c = Some(bi); let mut ch = vec![]; while let Some(x) = c { ch.push(x); c = h.sk[x].parent; }
                        for &x in ch.iter().rev() { if let Some(t) = e.tracks.iter().find(|t| t.usage == 0 && t.bone == h.sk[x].id) { q = q.mul(lmt::sample_q(&t.keys, (2 * k) as f64)); } } q };
                    let gp = |bi: usize| { let mut c = Some(bi); let mut ch = vec![]; while let Some(x) = c { ch.push(x); c = h.sk[x].parent; }
                        let (mut q, mut pp) = (math::QI, [0.0; 3]);
                        for &x in ch.iter().rev() {
                            let id = h.sk[x].id;
                            let t = if id == 0 { e.tracks.iter().find(|t| t.usage == 1 && t.bone == 0).map(|t| lmt::sample_v(&t.keys, (2 * k) as f64)).unwrap() } else { h.sk[x].off };
                            pp = math::add(pp, q.rot(t));
                            if let Some(t) = e.tracks.iter().find(|t| t.usage == 0 && t.bone == id) { q = q.mul(lmt::sample_q(&t.keys, (2 * k) as f64)); }
                        } pp };
                    let mut s = String::new();
                    for id in [16, 20, 8, 12, 4] { let i = h.index_of(id).unwrap(); s += &format!(" {}:{:.1}", id, math::len(math::sub(gp(i), hp.wp[i]))); }
                    println!("  f{} position diff cm (ankles, wrists, head){}", k, s);
                    for (ank, toe, ma, mt, ikn) in [(16, 17, "左足首", "左つま先", "左つま先ＩＫ"), (20, 21, "右足首", "右つま先", "右つま先ＩＫ")] {
                        let (ai, ti) = (h.index_of(ank).unwrap(), h.index_of(toe).unwrap());
                        let off = h.sk[ti].off;
                        let dg = gw(ai).rot(off); let do_ = hp.wr[ai].rot(off);
                        let (mai, mti, iki) = (m.idx[ma], m.idx[mt], m.idx[ikn]);
                        let dm = retarget::mir_v(math::sub(p.wp[mti], p.wp[mai]));
                        let ang = |a: math::V3, b: math::V3| math::dot(math::norm(a), math::norm(b)).clamp(-1.0, 1.0).acos().to_degrees();
                        println!("  f{} {} golden-vs-ours {:.1} ours-vs-mmd {:.1} golden-vs-mmd {:.1} toeIK residual {:.4} golden dir {:?}", k, ma, ang(dg, do_), ang(do_, dm), ang(dg, dm), math::len(math::sub(p.wp[mti], p.wp[iki])), math::norm(dg));
                    }
                }
                k += step;
            }
            let mut all = 0.0; let mut cnt = 0;
            for (b, s) in &stats { print!("{}:{:.1}/{:.0} ", b, s.0 / s.2 as f64, s.1); all += s.0; cnt += s.2; }
            for (b, s) in &ikstat { print!("
IK {} mean {:.2} cm max {:.2}", b, s.0 / s.2 as f64, s.1); }
            println!("
mean angle diff {:.2} deg over {} samples; root mean {:.2} cm max {:.2} cm", all / cnt as f64, cnt, rsum / nf as f64, rmax);
        }
        Some("--convert") => {
            // --convert vmd pmx mod3 lmt slot out.lmt : whole motion into one gesture slot
            let t0 = std::time::Instant::now();
            let v = vmd::read(&r(&a[2])).unwrap();
            let m = retarget::Mmd::new(pmx::read(&r(&a[3])).unwrap());
            let h = retarget::Hunter::new(skel::read_mod3(&r(&a[4])).unwrap(), &m).unwrap();
            let l = lmt::Lmt::read(r(&a[5])).unwrap();
            let slot: usize = a[6].parse().unwrap();
            let fv = a.get(8).map(|p| vmd::read(&r(p)).unwrap());
            let c = convert::convert(&v, &m, &h, 0, v.last_frame, true, fv.as_ref(), &crate::faces::default_map());
            let out = lmt::add_entry(&l, slot, slot, c.frames, -1, 2, &c.tracks, &[]).unwrap();
            std::fs::write(&a[7], &out).unwrap();
            println!("{} game frames, {} tracks, {:.1} s; {}", c.frames, c.tracks.len(), t0.elapsed().as_secs_f64(), c.notes.join("; "));
        }
        Some("--make-builtin") => {
            // --make-builtin gigi.pmx hunter.mod3 : writes src/data/gigi_skeleton.pmx (bones only) and src/data/hunter_skeleton.bin
            let d = r(&a[2]); let p = pmx::read(&d).unwrap();
            let mut o = d[..p.header_end].to_vec();
            for _ in 0..4 { o.extend_from_slice(&0i32.to_le_bytes()); }
            o.extend_from_slice(&d[p.bones_start..p.bones_end]);
            for _ in 0..8 { o.extend_from_slice(&0i32.to_le_bytes()); }
            let back = pmx::read(&o).unwrap();
            assert_eq!(back.bones.len(), p.bones.len());
            std::fs::create_dir_all("src/data").unwrap();
            std::fs::write("src/data/gigi_skeleton.pmx", &o).unwrap();
            let sk = skel::read_mod3(&r(&a[3])).unwrap();
            let mut b = vec![];
            for h in &sk { b.extend_from_slice(&(h.id as i16).to_le_bytes()); b.extend_from_slice(&(h.parent.map(|x| x as i16).unwrap_or(-1)).to_le_bytes()); for c in 0..3 { b.extend_from_slice(&(h.off[c] as f32).to_le_bytes()); } }
            std::fs::write("src/data/hunter_skeleton.bin", &b).unwrap();
            println!("gigi skeleton {} bytes ({} bones), hunter skeleton {} bones", o.len(), back.bones.len(), sk.len());
        }
        Some("--finder") => {
            // --finder out.zip : every gesture and pose slot shows its list number (arms up = tens, claps = ones)
            let h = retarget::Hunter::new(skel::builtin(), &retarget::Mmd::new(pmx::read(include_bytes!("data/gigi_skeleton.pmx")).unwrap())).unwrap();
            let mut files = vec![];
            let mut ls: Vec<lmt::Lmt> = gui::FILES.iter().map(|f| lmt::Lmt::read(f.vanilla.to_vec()).unwrap()).collect();
            for k in gui::KINDS.iter().filter(|k| k.finder) {
                let l = &mut ls[k.file];
                for (n, s) in gui::slot_list(l, k.lo, k.hi).into_iter().enumerate() {
                    let c = convert::finder_clip(&h, n as u32 + 1);
                    *l = lmt::Lmt::read(lmt::add_entry(l, s, s, c.frames, 0, 2, &c.tracks, &[]).unwrap()).unwrap();
                }
            }
            for (i, (f, l)) in gui::FILES.iter().zip(&ls).enumerate() { if gui::KINDS.iter().any(|k| k.finder && k.file == i) { files.push((f.path.to_string(), l.data.clone())); } }
            zipw::write_zip(std::path::Path::new(&a[2]), &files).unwrap();
            println!("finder pack written");
        }
        Some("--npc-pack") => {
            // --npc-pack <unpacked chunk folder> npcNNN out.zip : body, face and hair models of an NPC + their colour textures (built-in preview models)
            let (root, npc) = (std::path::PathBuf::from(&a[2]), a[3].clone());
            let mut files: Vec<(String, Vec<u8>)> = vec![];
            for part in ["", "_face", "_hair"] {
                for ext in ["mod3", "mrl3"] {
                    let rel = format!("npc/{0}/mod/{0}{1}.{2}", npc, part, ext);
                    let d = std::fs::read(root.join(&rel)).unwrap();
                    if ext == "mrl3" {
                        for path in model::mrl_albedo(&d).values() {
                            let rel_t = format!("{}.tex", path);
                            if files.iter().any(|x| x.0 == rel_t) { continue; }
                            // the file name on disk keeps its case
                            let dir = root.join(std::path::Path::new(&rel_t).parent().unwrap());
                            let want = std::path::Path::new(&rel_t).file_name().unwrap().to_string_lossy().to_string();
                            if let Some(e) = std::fs::read_dir(&dir).ok().and_then(|it| it.flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == want)) {
                                files.push((rel_t, std::fs::read(e.path()).unwrap()));
                            } else { println!("missing {}", rel_t); }
                        }
                    }
                    files.push((rel, d));
                }
            }
            zipw::write_zip(std::path::Path::new(&a[4]), &files).unwrap();
            for f in &files { println!("{} {}", f.0, f.1.len()); }
        }
        Some("--chars") => { let t = std::time::Instant::now(); let l = gui::find_characters(None); for (n, p) in &l { println!("{}  <- {}", n, p.display()); } println!("{} characters in {:?}", l.len(), t.elapsed()); }
        Some("--slots") => {
            for k in gui::KINDS.iter() { let l = lmt::Lmt::read(gui::FILES[k.file].vanilla.to_vec()).unwrap(); println!("{}: {:?}", k.title, gui::slot_list(&l, k.lo, k.hi)); }
        }
        _ => println!("usage: --dump-lmt f e | --roundtrip f src slot [out] | --vmd-info f | --pmx-info f | --skel f"),
    }
}
