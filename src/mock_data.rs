// TEMP TEMP
use crate::{
    Cathedra, Classroom, ClassroomType, DoubleWeek, Faculty, Lesson, LessonType, StudentGroup,
    Teacher, TeacherSpecialization,
};

pub fn get_data_from_cathedra(faculty: Faculty) -> (Vec<Cathedra>, Vec<Classroom>) {
    match faculty {
        Faculty::FacultyOfMathematicsAndComputerScience => (
            (vec![
                Cathedra {
                    name: "Комп'ютерні науки".to_string(),
                    teachers: vec![
                        Teacher {
                            name: "Юрченко Ігор Валерійович".to_string(),
                            schedule: crate::DoubleWeek::default(),
                            specialization: vec![
                                TeacherSpecialization::Lecturer,
                                TeacherSpecialization::LabAssistant,
                            ],
                            lessons: vec![
                                Lesson {
                                    name: "Бібліотеки мови Python".to_string(),
                                    the_type: LessonType::Lecture,
                                    is_mandatory: crate::IsMandatory::Elective(
                                        crate::LessonScope::Faculty(vec![208, 201]),
                                    ),
                                    times_per_week: 2,
                                    complexity: 2,
                                },
                                Lesson {
                                    name: "Бібліотеки мови Python".to_string(),
                                    the_type: LessonType::Laboratory,
                                    is_mandatory: crate::IsMandatory::Elective(
                                        crate::LessonScope::Faculty(vec![208, 201]),
                                    ),
                                    times_per_week: 2,
                                    complexity: 1,
                                },
                            ],
                        },
                        Teacher {
                            name: "Фонарюк Наталя Іллівна".to_string(),
                            schedule: crate::DoubleWeek::default(),
                            specialization: vec![TeacherSpecialization::LabAssistant],
                            lessons: vec![Lesson {
                                name: "Обробка зображень та мультимедія".to_string(),
                                the_type: LessonType::Laboratory,
                                is_mandatory: crate::IsMandatory::Elective(
                                    crate::LessonScope::Faculty(vec![208, 201]),
                                ),
                                times_per_week: 2,
                                complexity: 2,
                            }],
                        },
                        Teacher {
                            name: "Піддубна Лариса Андріївна".to_string(),
                            schedule: crate::DoubleWeek::default(),
                            specialization: vec![
                                TeacherSpecialization::LabAssistant,
                                TeacherSpecialization::Lecturer,
                                TeacherSpecialization::Practician,
                            ],
                            lessons: vec![
                                Lesson {
                                    name: "Бази даних та інформаційні системи".to_string(),
                                    the_type: LessonType::Lecture,
                                    is_mandatory: crate::IsMandatory::Mandatory(
                                        crate::LessonScope::Faculty(vec![208, 201]),
                                    ),
                                    times_per_week: 2,
                                    complexity: 3,
                                },
                                Lesson {
                                    name: "Бази даних та інформаційні системи".to_string(),
                                    the_type: LessonType::Laboratory,
                                    is_mandatory: crate::IsMandatory::Mandatory(
                                        crate::LessonScope::Faculty(vec![208, 201]),
                                    ),
                                    times_per_week: 2,
                                    complexity: 2,
                                },
                                Lesson {
                                    name: "Бази даних та інформаційні системи".to_string(),
                                    the_type: LessonType::Practical,
                                    is_mandatory: crate::IsMandatory::Mandatory(
                                        crate::LessonScope::Faculty(vec![208, 201]),
                                    ),
                                    times_per_week: 1,
                                    complexity: 2,
                                },
                            ],
                        },
                        Teacher {
                            name: "Маценко В. Г".to_string(),
                            schedule: crate::DoubleWeek::default(),
                            specialization: vec![
                                TeacherSpecialization::LabAssistant,
                                TeacherSpecialization::Lecturer,
                            ],
                            lessons: vec![
                                Lesson {
                                    name: "Обчислювальна геометрія та комп'ютерна графіка"
                                        .to_string(),
                                    the_type: LessonType::Lecture,
                                    is_mandatory: crate::IsMandatory::Elective(
                                        crate::LessonScope::Faculty(vec![208, 201]),
                                    ),
                                    times_per_week: 2,
                                    complexity: 4,
                                },
                                Lesson {
                                    name: "Обчислювальна геометрія та комп'ютерна графіка"
                                        .to_string(),
                                    the_type: LessonType::Laboratory,
                                    is_mandatory: crate::IsMandatory::Elective(
                                        crate::LessonScope::Faculty(vec![208, 201]),
                                    ),
                                    times_per_week: 2,
                                    complexity: 2,
                                },
                            ],
                        },
                    ],
                    student_groups: vec![StudentGroup {
                        id: 201,
                        schedule: DoubleWeek::default(),
                        num_members: 30,
                    }],
                },
                Cathedra {
                    name: "Середня освіта (Інформатика)".to_string(),
                    teachers: vec![
                        Teacher {
                            name: "Маковійчук Л. В.".to_string(),
                            schedule: crate::DoubleWeek::default(),
                            specialization: vec![TeacherSpecialization::Practician],
                            lessons: vec![Lesson {
                                name: "Професійна іноземна мова".to_string(),
                                the_type: LessonType::Practical,
                                is_mandatory: crate::IsMandatory::Elective(
                                    crate::LessonScope::Faculty(vec![208, 201]),
                                ),
                                times_per_week: 1,
                                complexity: 2,
                            }],
                        },
                        Teacher {
                            name: "Бігун Я. Й".to_string(),
                            schedule: crate::DoubleWeek::default(),
                            specialization: vec![
                                TeacherSpecialization::Lecturer,
                                TeacherSpecialization::LabAssistant,
                            ],
                            lessons: vec![Lesson {
                                name: "Обчислювальні методи".to_string(),
                                the_type: LessonType::Lecture,
                                is_mandatory: crate::IsMandatory::Mandatory(
                                    crate::LessonScope::Faculty(vec![208, 201]),
                                ),
                                times_per_week: 1,
                                complexity: 4,
                            }],
                        },
                        Teacher {
                            name: "Унгурян Г. М.".to_string(),
                            schedule: crate::DoubleWeek::default(),
                            specialization: vec![TeacherSpecialization::Practician],
                            lessons: vec![Lesson {
                                name: "Обчислювальні методи".to_string(),
                                the_type: LessonType::Laboratory,
                                is_mandatory: crate::IsMandatory::Mandatory(
                                    crate::LessonScope::Faculty(vec![208, 201]),
                                ),
                                times_per_week: 1,
                                complexity: 2,
                            }],
                        },
                    ],
                    student_groups: vec![StudentGroup {
                        id: 208,
                        schedule: DoubleWeek::default(),
                        num_members: 30,
                    }],
                },
            ]),
            vec![
                // TODO перевірити унікальність
                Classroom {
                    id: 32,
                    schedule: DoubleWeek::default(),
                    capacity: 30,
                    the_type: ClassroomType::Laboratory,
                },
                Classroom {
                    id: 39,
                    schedule: DoubleWeek::default(),
                    capacity: 150,
                    the_type: ClassroomType::Lecture,
                },
                Classroom {
                    id: 19,
                    schedule: DoubleWeek::default(),
                    capacity: 35,
                    the_type: ClassroomType::Laboratory,
                },
                Classroom {
                    id: 15,
                    schedule: DoubleWeek::default(),
                    capacity: 30,
                    the_type: ClassroomType::Laboratory,
                },
                Classroom {
                    id: 23,
                    schedule: DoubleWeek::default(),
                    capacity: 30,
                    the_type: ClassroomType::Practical,
                },
                Classroom {
                    id: 24,
                    schedule: DoubleWeek::default(),
                    capacity: 30,
                    the_type: ClassroomType::Practical,
                },
                Classroom {
                    id: 43,
                    schedule: DoubleWeek::default(),
                    capacity: 30,
                    the_type: ClassroomType::Laboratory,
                },
                Classroom {
                    id: 21,
                    schedule: DoubleWeek::default(),
                    capacity: 30,
                    the_type: ClassroomType::Laboratory,
                },
            ],
        ),
        _ => unimplemented!(),
    }
}
