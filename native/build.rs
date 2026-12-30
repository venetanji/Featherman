// Only embed the playable assets. The old engine, SDKs and signing files never enter the binary.
use std::{env, fs, path::PathBuf};
fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=story");
    let web = env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32";
    let mut paintings = String::from("[");
    let mut shots = String::from("[");
    for i in 1..=12 {
        let path = PathBuf::from(format!("story/{i:02}.h264"));
        let original = path.with_extension("jpg");
        let still = if web {
            let dest = out.join(format!("{i:02}.jpg"));
            let status = std::process::Command::new("ffmpeg")
                .args(["-nostdin", "-v", "error", "-y", "-i"])
                .arg(&original)
                .args(["-vf", "scale=764:1080:flags=lanczos", "-q:v", "3"])
                .arg(&dest)
                .status()
                .expect("ffmpeg is needed for the browser story illustrations");
            assert!(status.success(), "Could not resize {original:?}");
            dest
        } else {
            original.canonicalize().unwrap()
        };
        paintings.push_str(&format!("include_bytes!({still:?}),"));
        if !web && path.exists() {
            shots.push_str(&format!(
                "Some(include_bytes!({:?})),",
                path.canonicalize().unwrap()
            ));
        } else {
            shots.push_str("None,");
        }
    }
    paintings.push(']');
    fs::write(out.join("paintings.rs"), paintings).unwrap();
    shots.push(']');
    fs::write(out.join("shots.rs"), shots).unwrap();
    let mut images = String::from("&[\n");
    let mut add = |name: &str, file: &str| {
        println!("cargo:rerun-if-changed={file}");
        let path = fs::canonicalize(file).unwrap_or_else(|_| panic!("Missing {file}"));
        images.push_str(&format!("({name:?}, include_bytes!({path:?}) as &[u8]),\n"));
    };
    for n in ["chapter1_0", "chapter1_1"] {
        add(n, &format!("../res/maps/maptiles/chapter1/{n}.png"));
    }
    for n in ["STORE", "breeding", "wintering", "island/waterwave"] {
        add(n, &format!("../res/maps/tilesets/{n}.png"));
    }
    for i in 1..=8 {
        add(
            &format!("cliff{i}"),
            &format!("../res/maps/tilesets/cliffs/cliff{i}.png"),
        );
    }
    for i in 1..=6 {
        let mut files: Vec<_> = fs::read_dir(format!("../res/maps/tilesets/island/set{i}"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        files.sort();
        for f in files
            .iter()
            .filter(|p| p.extension().is_some_and(|x| x == "png"))
        {
            add(
                f.file_stem().unwrap().to_str().unwrap(),
                f.to_str().unwrap(),
            );
        }
    }
    for n in ["typhoon", "snow", "raindrop", "star"] {
        add(n, &format!("../cocosstudio/particles/{n}.png"));
    }
    for n in [
        "inGameUi/hud/pause-07",
        "nest/sticks1",
        "nest/sticks2",
        "nest/sticks3",
    ] {
        add(
            n.rsplit('/').next().unwrap(),
            &format!("../cocosstudio/spritesheets/{n}.png"),
        );
    }
    // The Cocos loop lengths differ, so keep each sequence intact.
    for (name, count) in [
        ("fish", 32),
        ("shrimp", 31),
        ("feather", 33),
        ("insect", 32),
        ("crab", 30),
    ] {
        for i in 0..count {
            add(
                &format!("{name}/{i}"),
                &format!("../cocosstudio/spritesheets/collectibles/{name}/{name}__{i:05}.png"),
            );
        }
    }
    add("loose", "../cocosstudio/particles/feather.png");
    add("horizon", "horizon.png");
    let mut sources = String::from("&[");
    let mut art = std::collections::BTreeSet::new();
    let mut scenes: Vec<_> = fs::read_dir("../cocosstudio")
        .unwrap()
        .map(|x| x.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "csd"))
        .collect();
    scenes.sort();
    for path in scenes {
        let key = path.file_stem().unwrap().to_str().unwrap();
        let file = path.canonicalize().unwrap();
        println!("cargo:rerun-if-changed={}", file.display());
        sources.push_str(&format!("({key:?},include_str!({file:?})),\n"));
        let xml = fs::read_to_string(path).unwrap();
        for p in roxmltree::Document::parse(&xml)
            .unwrap()
            .descendants()
            .filter_map(|n| n.attribute("Path"))
        {
            if (p.ends_with(".png") || p.ends_with(".jpg")) && !p.starts_with("Default/") {
                art.insert(p.to_string());
            }
        }
    }
    sources.push(']');
    fs::write(out.join("scenes.rs"), sources).unwrap();
    for path in art {
        add(&path, &format!("../cocosstudio/{path}"));
    }
    add("flight", "flight.png");
    images.push(']');
    fs::write(out.join("assets.rs"), images).unwrap();
}
