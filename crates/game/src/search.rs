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
    let ys: Vec<f64> = (0..=24).map(|i| -1.8 + f64::from(i) * 0.15).collect();
    let fars = [0.6, 0.9, 1.05, 1.2, 1.35];
    let frees = [None];
    let mut ways: Vec<(Option<[f64; 2]>, [f64; 2], [f64; 2])> = Vec::new();
    for free in frees {
        for a in &ys {
            for b in &ys {
                for left in fars {
                    ways.extend(fars.map(|right| (free, [-left, *a], [right, *b])));
                }
            }
        }
    }
    let mut kinds = vec!["lying"; MORE.len()];
    let mut scores = vec![[0_f64; MORE.len()]; ways.len()];
    for long in [false, true] {
        if long {
            crate::words::speak_long()
        } else {
            crate::words::speak("")
        }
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
                let is_low = (f64::from(space.window[3]) - 86.) / 2. < 85.;
                if upright {
                    kinds[nth] = if is_low { "low" } else { "tall" };
                }
                let lies = if !upright { 2 } else { usize::from(is_low) };
                let turned = |[x, y]: [f64; 2]| if upright { [x, y] } else { [y, x] };
                let [p, q] = crate::space::WAYS[cloud][lies].map(turned);
                let spot = |at: [f64; 2]| {
                    let parts = turned(at);
                    [0, 1].map(|i| from[i] + (parts[i] - p[i]) * (to[i] - from[i]) / (q[i] - p[i]))
                };
                let mut fixed: Vec<[i32; 4]> = corners(&zones, map.coins).to_vec();
                fixed.extend(map.plate(&zones));
                fixed.extend(map.dots(&zones, &space).iter().map(|([x, y], _)| [x - 4, y - 4, 9, 9]));
                let was = space.frees[cloud];
                let rows = |space: &Space| -> Vec<(usize, [i32; 4])> {
                    let labels = map.galaxy_labels((&zones, space, &camera), cloud);
                    labels.iter().map(|(_, label)| (label.rows.len(), label.place)).collect()
                };
                let (mut calm, mut last) = (Vec::new(), None);
                for (score, (free, a, b)) in scores.iter_mut().zip(&ways) {
                    if score[nth] >= 900. {
                        continue;
                    }
                    space.frees[cloud] = free.map_or(was, spot);
                    let mut suns: Vec<[i32; 2]> = clouds()[cloud]
                        .galaxies
                        .clone()
                        .map(|one| space.seen(&camera, space.sun(one)))
                        .collect();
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
                        let edge = (x - left).min(left + wide - x).min(y - top).min(top + high - y);
                        if (days == 1 || days == 7) && edge > 34 {
                            all += 30.;
                        }
                        stands.push((days, at));
                    }
                    let most = if upright { wide } else { high };
                    if apart(stands[0].1, stands[6].1) < 0.66 * f64::from(most.min(260)) {
                        all += 60.;
                    }
                    if all < 300. {
                        space.ways[cloud] = [[1e7, 1e7]; 2];
                        if calm.is_empty() || last != *free {
                            last = *free;
                            calm = rows(&space);
                        }
                        let [_, _, w0, h0] = calm[calm.len() - 1].1;
                        for (_, [x, y]) in stands {
                            let ball = [x - 5, y - 5, 11, 11];
                            let others = &calm[..calm.len() - 1];
                            all +=
                                60. * others.iter().filter(|(_, place)| meets(*place, ball)).count() as f64;
                            let is_free = |[a, b, c, d]: [i32; 4]| {
                                let taken = suns.iter().map(|[x, y]| [x - 9, y - 10, 19, 21]);
                                let mut taken =
                                    taken.chain(others.iter().map(|one| one.1)).chain(fixed.iter().copied());
                                b >= top - 4
                                    && b + d <= top + high
                                    && !taken.any(|one| meets(one, [a, b, c, d]))
                            };
                            let fits = |w: i32, h: i32| {
                                let seen = |a: i32| a >= 2 && a + w <= left + wide - 2;
                                let middle = (x - w / 2).clamp(2, left + wide - w - 2);
                                (-4..=4).any(|by| {
                                    seen(middle + by * 6) && is_free([middle + by * 6, y + 9, w, h])
                                }) || is_free([middle, y - 9 - h, w, h])
                                    || seen(x + 7) && is_free([x + 7, y - h / 2, w, h])
                                    || seen(x - 6 - w) && is_free([x - 6 - w, y - h / 2, w, h])
                            };
                            let (one, two) = text::broken(own(Item::Week), NARROW, false);
                            let long = |words: &str| text::width(words, false) + 4;
                            let small = long(one).max(two.map_or(0, long));
                            all += match () {
                                () if fits(w0, h0) => 0.,
                                () if fits(small, 50) => 1.,
                                () if fits(w0, 12) => 3.,
                                () if fits(small, 26) => 5.,
                                () => 60.,
                            };
                        }
                    }
                    score[nth] += all;
                }
            }
        }
    }
    for (group, moved) in
        ["tall", "low", "lying", "tall low", "tall lying"].into_iter().map(|group| (group, false))
    {
        let range: Vec<usize> = (0..MORE.len()).filter(|k| group.contains(kinds[*k])).collect();
        let sum = |i: usize| range.iter().map(|k| scores[i][*k]).sum::<f64>();
        let mut order: Vec<usize> = (0..ways.len()).filter(|i| ways[*i].0.is_some() == moved).collect();
        order.sort_by(|a, b| sum(*a).total_cmp(&sum(*b)));
        for i in order.into_iter().take(14) {
            let (free, a, b) = ways[i];
            let each: Vec<String> =
                range.iter().map(|k| format!("{} {:.0}", MORE[*k].0, scores[i][*k])).collect();
            println!("WAY {cloud} [{group}] {:.0}: {a:.2?} {b:.2?} {free:?} | {}", sum(i), each.join(", "));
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
