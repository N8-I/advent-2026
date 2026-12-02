use std::io::prelude::*;
use std::fs::read_to_string;
use std::io::BufReader;
use std::collections::HashMap;

fn main() {

    let mut nums = HashMap::new();

    let mut top:Vec<(u32,u32)> = Vec::new();


    top.push((0,0));
    top.push((0,0));
    top.push((0,0));
    
    
    for line in read_to_string("input.txt").unwrap().lines() {
        let line_number:u32 = line.to_string().trim().parse().unwrap();
        let count = nums.entry(line_number).or_insert(0);
        *count += 1;
        println!("{line_number} is {count}");

        for (num,last_count) in top.iter_mut() {
            if ( *num == line_number ) {
                *last_count = *count;
                continue;
            }

            println!("Reached {last_count} {count}");
            if ( *last_count < *count ) {
                println!("updating top");
                *last_count = *count;

                *num == line_number;
            }

        }
    }

    let mut output = 0;

    for (num, count) in top.iter_mut() {
        
        if(output == 0){
            output = *num;
            continue;
        }
        output = output * *num;

    }

    println!("Output: {output}");
    
}
