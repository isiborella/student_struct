#[derive(Debug)]
struct Student{
    name: String,
    grade: f32,
}

impl Student{
    fn new(
        name: String,
        grade: f32,
    ) -> Self{
        Self{
            name,
            grade,
        }
    }

    fn summary(&self){
        &self.name;
        &self.grade;
        println!("{} has a grade of {}", self.name, self.grade);
    }
}

fn main () {
    let student1 = Student::new(String::from("Chris-Ugochukwu Princess"),86.5,);
    student1.summary();

    // println!("student1 is {:?}",student1);
}

