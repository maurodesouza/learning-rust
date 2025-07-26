const NUMBER: i32 = 100;

fn get_prime_numbers_until(value: i32) {
    if value <= 1 {
        println!("There are no prime numbers less than 2.");
        return;
    }

    let mut prime_numbers = Vec::new();

    for number in 2..=value {
        if number == 2 || number == 3 {
            prime_numbers.push(number);

            continue;
        }

        let square_root = number.isqrt();
        let is_prime = (2..=square_root).fold(true, |acc, value| {
            if !acc {
                return acc;
            }

            return !(number % value == 0)
        });

        if is_prime {
            prime_numbers.push(number);
        }
    }

    println!("The prime numbers until {value} are: {:?}", prime_numbers);
}

fn get_prime_number_alternative(value: i32) {
    if value <= 1 {
        println!("There are no prime numbers less than 2.");
        return;
    }


    let mut prime_numbers = Vec::new();

    for number in 2..=value {
        if number == 2 || number == 3 {
            prime_numbers.push(number);

            continue;
        }

        let square_root = number.isqrt();
        let is_not_prime = (2..=square_root).any(|value| number % value == 0);

        if !is_not_prime {
            prime_numbers.push(number);
        }
    }

    println!("The prime numbers until {value} are: {:?}", prime_numbers);
}

fn get_prime_numbers_alternative_2(value: i32) {
    if value <= 1 {
        println!("There are no prime numbers less than 2.");
        return;
    }

    let mut prime_numbers = Vec::new();

    for number in 2..=value {
        if number == 2 || number == 3 {
            prime_numbers.push(number);

            continue;
        }

        let square_root = number.isqrt();
        let is_prime = (2..=square_root).all(|value| number % value != 0);

        if is_prime {
            prime_numbers.push(number);
        }
    }

    println!("The prime numbers until {value} are: {:?}", prime_numbers);
}


fn get_prime_number_with_sieve_of_eratosthenes(value: i32) {
    if value <= 1 {
        println!("There are no prime numbers less than 2.");
        return;
    }

    let size = (value + 1) as usize;
    let mut prime_numbers = vec![true; size];

    prime_numbers[0] = false;
    prime_numbers[1] = false;

    for index in 2..size {
        if !prime_numbers[index] { continue; }

        let mut next = index * index;

        while next < size {
            prime_numbers[next] = false;
            next += index;
        }
    }

    let result: Vec<i32> = prime_numbers
        .iter()
        .enumerate()
        .filter_map(|(index, is_prime)| if *is_prime { Some(index as i32) } else { None })
        .collect();

    println!("The prime numbers until {value} are: {:?}", result);
}

fn sieve_eratosthenes_odd_only(value: i32) {
    if value <= 1 {
        println!("There are no prime numbers less than 2.");
        return;
    }

    if value == 2 {
        println!("The prime numbers until 2 are: {:?}", vec![2]);
    }

    let size = ((value - 1) / 2) as usize;
    let mut prime_numbers = vec![true; size];

    for index in 0..=(size - 3) {
        if !prime_numbers[index] { continue; }
        
        let number = 2 * index + 3;
        let mut next: usize = (number * number - 3) / 2;

        while next < size {
            prime_numbers[next] = false;
            next += number;
        }
    }

    let mut result: Vec<i32> = prime_numbers
        .iter()
        .enumerate()
        .filter_map(|(index, is_prime)| if *is_prime { Some((2 * index + 3) as i32) } else { None })
        .collect();

    result.insert(0, 2);

    println!("The prime numbers until {value} are: {:?}", result);
}

pub fn exec() {
    get_prime_numbers_until(NUMBER);
    get_prime_number_alternative(NUMBER);
    get_prime_numbers_alternative_2(NUMBER);
    get_prime_number_with_sieve_of_eratosthenes(NUMBER);
    sieve_eratosthenes_odd_only(NUMBER);
}