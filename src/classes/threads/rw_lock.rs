use rand::Rng;
use std::{sync::{Arc, RwLock}, thread, time::{Duration, Instant}};

const TOTAL_READ_THREADS: usize = 4;
const TOTAL_WRITE_THREADS: usize = 2;

const THREAD_LIFE_TIME_IN_SECS: u64 = 10;

#[derive(Debug)]
enum Theme {
    DARK,
    LIGHT
}

#[derive(Debug)]
enum Language {
    IN,
    PT,
    ES
}

impl Language {
    fn count() -> usize {
        3
    }
}

struct Config {
    volume: u8,
    theme: Theme,
    language: Language
}

pub fn exec() {
    let config = Config {
        language: Language::IN,
        theme: Theme::DARK,
        volume: 80
    };

    let options = ["language", "theme", "volume"];
    let total_options = options.len();

    let mut handles = Vec::new();

    let options_arc = Arc::new(options);
    let config_arc = Arc::new(RwLock::new(config));

    for _ in 1..=TOTAL_READ_THREADS {
        let start = Instant::now();

        let config_arc_clone = Arc::clone(&config_arc);
        let options_arc_clone = Arc::clone(&options_arc);

        handles.push(
            thread::spawn(move || {
                let mut random_generator = rand::rng();

                loop {
                    if Instant::now().duration_since(start).as_secs() > THREAD_LIFE_TIME_IN_SECS {
                        break
                    }

                    thread::sleep(Duration::from_millis(800));

                    let option_index = random_generator.random_range(0..total_options);
                    let option = options_arc_clone[option_index];

                    let rw_config = config_arc_clone.read().unwrap();

                    match option {
                        "language" => println!("Thread {:?} is reading the language config: {:?}", thread::current().id(), rw_config.language),
                        "theme" => println!("Thread {:?} is reading the theme config: {:?}", thread::current().id(), rw_config.theme),
                        "volume" => println!("Thread {:?} is reading the volume config: {:?}", thread::current().id(), rw_config.volume),
                        unknown =>  println!("Thread {:?} is reading an unknown config: {:?}", thread::current().id(), unknown),
                    }
                }
            })
        );
    }

    for _ in 1..=TOTAL_WRITE_THREADS {
        let start = Instant::now();

        let config_arc_clone = Arc::clone(&config_arc);
        let options_arc_clone = Arc::clone(&options_arc);

        handles.push(
            thread::spawn(move || {
                let mut random_generator = rand::rng();

                loop {
                    if Instant::now().duration_since(start).as_secs() > THREAD_LIFE_TIME_IN_SECS {
                        break
                    }

                    thread::sleep(Duration::from_millis(2500));

                    let option_index = random_generator.random_range(0..total_options);
                    let option = options_arc_clone[option_index];

                    let mut rw_config = config_arc_clone.write().unwrap();

                    match option {
                        "language" => {
                            println!("Thread {:?} is updating the language config.", thread::current().id());

                            let option_index = random_generator.random_range(0..Language::count() - 1);

                            rw_config.language = match rw_config.language {
                                Language::IN => match option_index {
                                    0 => Language::ES,
                                    1 => Language::PT,
                                    _ => Language::IN,
                                },
                                Language::PT => match option_index {
                                    0 => Language::ES,
                                    1 => Language::IN,
                                    _ => Language::PT,

                                },
                                Language::ES => match option_index {
                                    0 => Language::IN,
                                    1 => Language::PT,
                                    _ => Language::ES,
                                },
                            }
                        },
                        "theme" => {
                            println!("Thread {:?} is updating the theme config.", thread::current().id());

                            rw_config.theme = match rw_config.theme {
                                Theme::DARK => Theme::LIGHT,
                                Theme::LIGHT => Theme::DARK,
                            }
                        },
                        "volume" => {
                            println!("Thread {:?} is updating the volume config.", thread::current().id());

                            rw_config.volume = random_generator.random_range(0..=100) as u8;
                        },
                        unknown =>  println!("Thread {:?} is reading an unknown config: {:?}", thread::current().id(), unknown),
                    }
                }
            })
        );
    }

    for handle in handles {
        handle.join().unwrap()
    }
}
