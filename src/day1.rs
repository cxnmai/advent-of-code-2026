use std::collections::HashMap;

pub fn product_of_three_most_common(ids: Vec<i32>) -> i32 {
    let mut freqs = HashMap::new();
    let mut top_three = vec![-1; 3];
    
    for &id in ids.iter() {
        if let Some(freq) = freqs.get(&id) {
            let new_freq = freq + 1;
            freqs.insert(id, new_freq);
            if top_three.contains(&id) {
                continue;
            }
            for (i, val) in top_three.iter().enumerate().rev() {
              if *val == -1 {
                top_three[i] = id;
                break;
              }
              if new_freq > *freqs.get(val).unwrap() {
                    top_three[i] = id;
                    break;
                }
            }
        } else {
            freqs.insert(id, 1);
            for (i, val) in top_three.iter().enumerate().rev() {
                if *val == -1 {
                  top_three[i] = id;
                  break;
              }
                if 1 >= *freqs.get(val).unwrap() {
                    top_three[i] = id;
                    break;
                }
            }
        }
    }

    top_three[0] * top_three[1] * top_three[2]
}

pub fn product_of_three_least_common(ids: Vec<i32>) -> i32 {
    let mut freqs = HashMap::new();
    let mut bot_three = vec![-1; 3];
    
    for &id in ids.iter() {
        if let Some(freq) = freqs.get(&id) {
            let new_freq = freq + 1;
            freqs.insert(id, new_freq);
        } else {
            freqs.insert(id, 1);
        }
    }

    for (&id, &freq) in freqs.iter() {
        if let Some(i) = bot_three.iter().position(|&val| val == -1) {
            bot_three[i] = id;
            continue;
        }
        let (i, max_val) = bot_three.iter().enumerate().max_by_key(|&(_, val)| freqs[val]).unwrap();
        if freq < freqs[max_val] {
            bot_three[i] = id;
        }
    }

    bot_three[0] * bot_three[1] * bot_three[2]
}

