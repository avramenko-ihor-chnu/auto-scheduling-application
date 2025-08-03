use schedule::*;
fn main() {
    let (cathedra_data, mut all_classrooms) = mock_data::get_data_from_cathedra(
        schedule::Faculty::FacultyOfMathematicsAndComputerScience,
    );
    println!(
        "from `main(): `one_cathedara_to_be_processed.student_groups.len` is {:?}",
        cathedra_data.len()
    );

    let one_cathedra_to_be_processed = cathedra_data.clone().pop().unwrap(); // Зверніть увагу, що оригінал не може бути модифікований
    // Оригінай це клей який тримає, незмінність якого гаранутує можливість отримати необхідні данні
    let Cathedra {
        teachers: mut all_teachers_from_1st, // Модифікуємо тільки клон
        student_groups: mut all_students_from_1st,
        ..
    } = one_cathedra_to_be_processed.clone();
    let all_lessons_from_1st = one_cathedra_to_be_processed.get_all_group_id().clone();
    let mut binding = all_teachers_from_1st[0].clone();
    let example_lesson = binding
        .pop_lessons_to_be_served(all_students_from_1st[0].clone())
        .unwrap();
    println!(
        "from `main(): `one_cathedara_to_be_processed.student_groups.len` is {:#?}",
        cathedra_data.len()
    );

    let number_of_students_for_example_lesson = one_cathedra_to_be_processed
        .get_student_number_for_lesson(&example_lesson.clone(), &cathedra_data)
        .clone();

    // Cathedra::serve_lesson( FIXME
    //     example_lesson,
    //     &mut all_teachers_from_1st[0],
    //     &mut all_students_from_1st[0],
    //     &mut all_classrooms,
    //     number_of_students_for_example_lesson,
    // );
    DoubleWeek::advanced_put_lesson_3(
        // TEMP, у майбутніх версіях користувач не буде в ручну визначати позицію для урока
        &mut all_teachers_from_1st[0].schedule,
        &mut all_students_from_1st[0].schedule,
        &mut all_classrooms[0].schedule,
        example_lesson,
        AdvancedLessonIdentifier::OddWeek(LessonIdentifier::Mon(1)),
    );

    println!("{:#?}", all_teachers_from_1st[0].schedule);
    println!("{:#?}", all_students_from_1st[0].schedule);
    println!("{:#?}", all_classrooms[0].schedule);
}
