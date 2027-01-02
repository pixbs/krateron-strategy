// Thrown away again: looks for ways of the weekly planet that are free.
const MORE: [(&str, Screen); 13] = [
    ("phone", PHONE),
    ("small", SMALL),
    ("tablet", TABLET),
    ("window", WINDOW),
    ("play", Screen { width: 1080, height: 1920, density: 3., covered: [0.; 4] }),
    ("closed", Screen { width: 1398, height: 2034, density: 3., covered: [0., 84., 34., 0.] }),
    ("half", Screen { width: 720, height: 1000, density: 1., covered: [0.; 4] }),
    ("desktop", DESKTOP),
    ("lying", Screen { width: 1688, height: 780, density: 2., covered: [0., 0., 21., 0.] }),
    ("low", LOW),
    ("full", Screen { width: 1920, height: 1080, density: 1., covered: [0.; 4] }),
    ("wide", Screen { width: 2360, height: 1640, density: 2., covered: [24., 0., 20., 0.] }),
    ("open", Screen { width: 2853, height: 2007, density: 3., covered: [0., 84., 34., 0.] }),
];

fn search(cloud: usize) {
    crate::unwritten::take_whole_map();
    let coarse = std::env::var("FREES").is_ok();
    let step = if coarse { 0.2 } else { 0.1 };
    let count = (2.4_f64 / step).round() as i32;
    let ys: Vec<f64> = (0..=count).map(|i| -1.2 + f64::from(i) * step).collect();
    let mut frees = vec![None];
    if coarse {
        for x in [-1., -0.5, 0., 0.5, 1.] {
            frees.extend((0..9).map(|i| Some([x, -1. + f64::from(i) * 0.25])));
        }
    }
    let mut ways = Vec::new();
    for free in &frees {
        for a in &ys {
            for b in &ys {
                for far in if coarse { vec![1.15] } else { vec![1.05, 1.2] } {
                    ways.push((*free, [-far, *a], [far, *b]));
                }
            }
        }
    }
    let mut scores = vec![[0_f64; MORE.len()]; ways.len()];
    for long in [false, true] {
        if long { crate::words::speak_long() } else { crate::words::speak("") }
        for (nth, (_, screen)) in MORE.into_iter().enumerate() {
            let before = (0..clouds()[cloud].galaxies.start).flat_map(within).count();
            for won in [before.max(7), planets().len()] {
                let shared = Shared { now: week::SHOWN, ..shown(won, 0) };
                let (mut map, ..) = begin(shared, screen, far);
                (map.at, map.time, map.galaxy) = (At::Cloud(cloud), 0., clouds()[cloud].galaxies.start);
                let zones = Zones::new(&screen);
                let mut space = map.space(&zones);
                let camera = space.stand(At::Cloud(cloud), 0.);
                let [from, to] = space.ways[cloud];
                let upright = zones.upright;
                let spot = |[x, y]: [f64; 2]| {
                    let parts = if upright { [x, y] } else { [y, x] };
                    [0, 1].map(|i| (from[i] + to[i]) / 2. + parts[i] * (to[i] - from[i]) / 2.)
                };
                let mut fixed: Vec<[i32; 4]> = corners(&zones, map.coins).to_vec();
                fixed.extend(map.plate(&zones));
                fixed.extend(map.dots(&zones, &space).iter().map(|([x, y], _)| [x - 4, y - 4, 9, 9]));
                let own = space.frees[cloud];
                let rows = |space: &Space| -> Vec<(usize, [i32; 4])> {
                    let labels = map.galaxy_labels((&zones, space, &camera), cloud);
                    labels.iter().map(|(_, label)| (label.rows.len(), label.place)).collect()
                };
                for (score, (free, a, b)) in scores.iter_mut().zip(&ways) {
                    if score[nth] >= 400. {
                        continue;
                    }
                    space.frees[cloud] = free.map_or(own, spot);
                    let mut suns: Vec<[i32; 2]> =
                        clouds()[cloud].galaxies.clone().map(|one| space.seen(&camera, space.sun(one))).collect();
                    let gone = space.seen(&camera, space.frees[cloud]);
                    let apart = |[x, y]: [i32; 2], [u, v]: [i32; 2]| f64::from(x - u).hypot(f64::from(y - v));
                    if free.is_some() && suns.iter().any(|sun| apart(*sun, gone) < 46.) {
                        score[nth] += 400.;
                        continue;
                    }
                    suns.push(gone);
                    space.ways[cloud] = [spot(*a), spot(*b)];
                    let [left, top, wide, high] = space.window;
                    let mut all = 0.;
                    let mut stands = Vec::new();
                    for days in 1..=7 {
                        space.days = days;
                        let at = space.seen(&camera, space.weekly(cloud));
                        let [x, y] = at;
                        if x < left + 9 || x > left + wide - 9 || y < top - 4 || y > top + high - 22 {
                            all += 60.;
                        }
                        for sun in &suns {
                            let far = apart(*sun, at);
                            if far < 20. {
                                all += 60.;
                            } else if far < 27. {
                                all += (27. - far) * 1.5;
                            }
                        }
                        if fixed.iter().any(|one| meets(*one, [x - 6, y - 6, 13, 13])) {
                            all += 60.;
                        }
                        stands.push((days, at));
                    }
                    if all < 200. {
                        space.days = 1;
                        let real = space.ways[cloud];
                        space.ways[cloud] = [[1e7, 1e7]; 2];
                        let calm = rows(&space);
                        space.ways[cloud] = real;
                        for (days, [x, y]) in stands {
                            space.days = days;
                            let now = rows(&space);
                            let (mine, others) = now.split_last().unwrap();
                            let ball = [x - 5, y - 5, 11, 11];
                            for ((count, place), (then, _)) in others.iter().zip(&calm) {
                                all += if meets(*place, ball) { 60. } else { 0. };
                                all += if meets(*place, mine.1) { 60. } else { 0. };
                                all += if count < then { 6. } else { 0. };
                            }
                            let taken = suns.iter().map(|[x, y]| [x - 9, y - 10, 19, 21]);
                            if taken.chain(fixed.iter().copied()).any(|one| meets(one, mine.1)) {
                                all += 60.;
                            }
                            let [_, _, wide, high] = mine.1;
                            // Its name alone, without what it says.
                            all += if high < 30 && mine.0 < 3 && wide < 60 { 5. } else { 0. };
                            all += if (mine.1[0] + wide / 2 - x).abs() > 14 { 2. } else { 0. };
                            all += if mine.1[1] < y { 1. } else { 0. };
                        }
                    }
                    score[nth] += all;
                }
            }
        }
    }
    for (group, range) in [("upright", 0..7), ("lying", 7..13), ("both", 0..13)] {
        let sum = |i: usize| scores[i][range.clone()].iter().sum::<f64>();
        let mut order: Vec<usize> = (0..ways.len()).collect();
        order.sort_by(|a, b| sum(*a).total_cmp(&sum(*b)));
        for i in order.into_iter().take(if coarse { 14 } else { 10 }) {
            let (free, a, b) = ways[i];
            let each: Vec<String> =
                range.clone().map(|k| format!("{} {:.0}", MORE[k].0, scores[i][k])).collect();
            println!("WAY {cloud} {group} {:.0}: {a:.1?} {b:.1?} free {free:?} | {}", sum(i), each.join(", "));
        }
    }
}

#[test]
#[ignore]
fn search_0() {
    search(0);
}
#[test]
#[ignore]
fn search_1() {
    search(1);
}
#[test]
#[ignore]
fn search_2() {
    search(2);
}
#[test]
#[ignore]
fn search_3() {
    search(3);
}
