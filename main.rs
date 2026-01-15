fn array_length() {
    let arr = [1, 2, 3, 4, 5];
    println!("The length of array: {}", arr.len());
}

fn array_push() {
    let mut car_arr= vec!["Volvo", "BMW", "Ford"];
    car_arr.push("Honda");
    println!("after push in car array: {:?}",car_arr);
}
fn array_pop(){
    let mut arr= vec![1,2,3,4,5];
    arr.pop();
    println!("after pop: {:?}",arr);
}
fn array_shift() {
    let mut arr= vec![1,2,3,4,5];
    arr.remove(0);
    println!("after shift the array{:?}",arr);
}
fn array_unshift() {
    let mut arr= vec![2,3,4,5];
    arr.insert(0,1);
    println!("array after unshift: {:?}",arr);
}
fn array_slice() {
    let arr = vec![1,2,3,4,5,6];
    let slice =&arr[1..4];
    println!("{:?}",slice);
}
fn array_splice() {
    let mut arr= vec![1,2,3,4,5,6,7];
    arr.insert(2,8);
    println!("{:?}",arr);
    arr.remove(3);
    println!("{:?}",arr);
}
fn array_map(){
    let arr = vec![8,4,10,6];
    let mut new_arr = Vec::new();
    
    for x in arr {
        new_arr.push(x/2);
    }

    println!(" the new array after mapping (/): {:?}", new_arr);
}
fn array_filter() {
    let arr =vec![1,2,4,3,6,5,7,8];
    let mut new_arr= Vec::new();

    for x in arr{
       if x > 4 {
            new_arr.push(x);
        } 
    }
    println!("element that are greater then 4 in array: {:?}",new_arr);
}
fn array_reduce() {
    let arr= vec![30,50,60];
    let mut result=0;
    for x in arr{
        result= result +x;
    }
    println!("the array reduce: {}",result);
}
fn array_find() {
    let arr = vec![1,2,3,4,5];

    for x in arr {
        if 5 > x && x > 3 {
            println!("{}", x);
            break;
        }
    }
}
fn array_find_index() {
    let arr = vec![1,2,3,4,5];

    for (i, x) in arr.iter().enumerate() {
        if 5 > *x && *x > 3 {
            println!("Index of result element: {}", i);
            break;
        }
    }
}
fn array_some() {
    let arr = vec![1,2,3,4,5,6,7,8];
    let mut result = false;

    for x in arr {
        if x > 3 {   
            result = true; 
        }
    }
    println!("any elements are greater than 3:  {}", result);
}
fn array_every() {
    let arr = vec![1,2,3,4,5,6,7,8];
    let mut result = false;

    for x in arr {
        if x > 0 {   
            result = true; 
        }
    }
    println!("if all elements are greater than 0:  {}", result)
}
fn array_includes() {
    let arr = vec![1,2,3,4,5,6,7,8];
    let mut result = false;

    for x in arr {
        if x == 4 {   
            result = true; 
        }
    }
    println!("the element 4 in array is included:  {}", result);
}
fn array_index_of() {
    let arr = vec![1,2,3,4,5];

    for (i, x) in arr.iter().enumerate() {
        if *x==2 {
            println!("Index of element 2 in the array: {}", i);
            break;
        }
    }

}
fn  array_last_index_of() {
    let arr = vec![1,2,3,4,5];

    for (i, x) in arr.iter().enumerate() {
        if *x==5 {
            println!("Index of last element 5 in the array: {}", i);
            break;
        }
    }
} 
fn array_reverse() {
    let mut arr=vec![2,4,3,5,6,7];
    arr.reverse();
    println!("the reverse of an array: {:?}",arr)
}
fn array_sort() {
    let mut arr=vec![2,3,4,1,5,7,6,8,0];
    arr.sort();
    println!("the sor of an array: {:?}",arr);
}
fn array_concat() {
    let arr1 = vec![1, 2];
    let arr2 = vec![3, 4];

    let mut new_arr = Vec::new();

    new_arr.extend(arr1);
    new_arr.extend(arr2);

    println!("the new concatenated array: {:?}", new_arr);
}

fn main() {
    array_length();
    array_push();
    array_pop();
    array_shift();
    array_unshift();
    array_slice();
    array_splice();
    array_map();
    array_filter();
    array_reduce();
    array_find();
    array_find_index();
    array_some();
    array_every();
    array_includes();
    array_index_of();
    array_last_index_of();
    array_reverse();
    array_sort();
    array_concat();
}
