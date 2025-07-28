use crate::{Faculty, FacultyDataWrapper, TeacherSpecialization};

pub fn pull_data_from_faculty<'a>(faculty: Faculty) -> FacultyDataWrapper {
    match faculty {
        Faculty::NauchnonaukovyiInstitutBiolohiiKhimiiTaBioresursiv => FacultyDataWrapper {
            vec_cathedra: vec![
                "Кафедра біохімії та біотехнології",
                "Кафедра екології та біомоніторингу",
                "Кафедра молекулярної генетики та біотехнології",
            ]
            .iter()
            .map(|&x| String::from(x))
            .collect(),

            vec_discipline: vec![
                (
                    "Біохімія",
                    1,
                    "Кафедра біохімії та біотехнології",
                    "кафедра",
                ),
                (
                    "Молекулярна біологія",
                    2,
                    "Кафедра молекулярної генетики та біотехнології",
                    "кафедра",
                ),
                (
                    "Екологія",
                    3,
                    "Кафедра екології та біомоніторингу",
                    "факультет",
                ),
                (
                    "Генетика",
                    4,
                    "Кафедра молекулярної генетики та біотехнології",
                    "університет",
                ),
            ]
            .iter()
            .map(|(a, b, c, d)| (a.to_string(), *b, c.to_string(), d.to_string()))
            .collect(),

            vec_teachers: vec![
                (
                    "Іванов І.І.",
                    "Кафедра біохімії та біотехнології",
                    TeacherSpecialization::Lecturer,
                ),
                (
                    "Петрова П.П.",
                    "Кафедра молекулярної генетики та біотехнології",
                    TeacherSpecialization::Practician,
                ),
                (
                    "Сидоренко С.С.",
                    "Кафедра екології та біомоніторингу",
                    TeacherSpecialization::LabAssistant,
                ),
            ]
            .iter()
            .map(|(a, b, c)| (a.to_string(), b.to_string(), c.clone()))
            .collect(),

            vec_student_groups: vec![
                (
                    101,
                    "Кафедра біохімії та біотехнології",
                    vec!["Біохімія", "Молекулярна біологія"],
                ),
                (
                    202,
                    "Кафедра молекулярної генетики та біотехнології",
                    vec!["Генетика"],
                ),
                (303, "Кафедра екології та біомоніторингу", vec!["Екологія"]),
            ]
            .iter()
            .map(|(a, b, c)| (*a, b.to_string(), c.iter().map(|x| x.to_string()).collect()))
            .collect(),
        },

        Faculty::NauchnonaukovyiInstitutFizykotekhnichnykhTaKompiuternykhNauk => {
            FacultyDataWrapper {
                vec_cathedra: vec![
                    "Кафедра електроніки і енергетики",
                    "Кафедра радіотехніки та інформаційної безпеки",
                    "Кафедра інформаційних технологій та комп'ютерної фізики",
                ]
                .iter()
                .map(|&x| String::from(x))
                .collect(),

                vec_discipline: vec![
                    (
                        "Електротехніка",
                        1,
                        "Кафедра електроніки і енергетики",
                        "кафедра",
                    ),
                    (
                        "Квантова фізика",
                        2,
                        "Кафедра інформаційних технологій та комп'ютерної фізики",
                        "факультет",
                    ),
                    (
                        "Кібербезпека",
                        3,
                        "Кафедра радіотехніки та інформаційної безпеки",
                        "університет",
                    ),
                    (
                        "Програмування",
                        4,
                        "Кафедра інформаційних технологій та комп'ютерної фізики",
                        "кафедра",
                    ),
                ]
                .iter()
                .map(|(a, b, c, d)| (a.to_string(), *b, c.to_string(), d.to_string()))
                .collect(),

                vec_teachers: vec![
                    (
                        "Коваленко К.К.",
                        "Кафедра електроніки і енергетики",
                        TeacherSpecialization::Lecturer,
                    ),
                    (
                        "Мельник М.М.",
                        "Кафедра інформаційних технологій та комп'ютерної фізики",
                        TeacherSpecialization::Practician,
                    ),
                    (
                        "Шевченко Ш.Ш.",
                        "Кафедра радіотехніки та інформаційної безпеки",
                        TeacherSpecialization::LabAssistant,
                    ),
                ]
                .iter()
                .map(|(a, b, c)| (a.to_string(), b.to_string(), c.clone()))
                .collect(),

                vec_student_groups: vec![
                    (
                        104,
                        "Кафедра інформаційних технологій та комп'ютерної фізики",
                        vec!["Програмування"],
                    ),
                    (
                        205,
                        "Кафедра радіотехніки та інформаційної безпеки",
                        vec!["Кібербезпека"],
                    ),
                    (
                        306,
                        "Кафедра електроніки і енергетики",
                        vec!["Електротехніка"],
                    ),
                ]
                .iter()
                .map(|(a, b, c)| (*a, b.to_string(), c.iter().map(|x| x.to_string()).collect()))
                .collect(),
            }
        }

        Faculty::FakultetMatematykyTaInformatyky => FacultyDataWrapper {
            vec_cathedra: vec![
                "Кафедра алгебри та інформатики",
                "Кафедра диференціальних рівнянь",
                "Кафедра математичного аналізу",
            ]
            .iter()
            .map(|&x| String::from(x))
            .collect(),

            vec_discipline: vec![
                ("Алгебра", 1, "Кафедра алгебри та інформатики", "кафедра"),
                (
                    "Математичний аналіз",
                    2,
                    "Кафедра математичного аналізу",
                    "факультет",
                ),
                (
                    "Диференціальні рівняння",
                    3,
                    "Кафедра диференціальних рівнянь",
                    "університет",
                ),
                (
                    "Дискретна математика",
                    4,
                    "Кафедра алгебри та інформатики",
                    "кафедра",
                ),
            ]
            .iter()
            .map(|(a, b, c, d)| (a.to_string(), *b, c.to_string(), d.to_string()))
            .collect(),

            vec_teachers: vec![
                (
                    "Бондаренко Б.Б.",
                    "Кафедра алгебри та інформатики",
                    TeacherSpecialization::Lecturer,
                ),
                (
                    "Ткаченко Т.Т.",
                    "Кафедра математичного аналізу",
                    TeacherSpecialization::Practician,
                ),
                (
                    "Лисенко Л.Л.",
                    "Кафедра диференціальних рівнянь",
                    TeacherSpecialization::LabAssistant,
                ),
            ]
            .iter()
            .map(|(a, b, c)| (a.to_string(), b.to_string(), c.clone()))
            .collect(),

            vec_student_groups: vec![
                (
                    107,
                    "Кафедра алгебри та інформатики",
                    vec!["Алгебра", "Дискретна математика"],
                ),
                (
                    208,
                    "Кафедра математичного аналізу",
                    vec!["Математичний аналіз"],
                ),
                (
                    309,
                    "Кафедра диференціальних рівнянь",
                    vec!["Диференціальні рівняння"],
                ),
            ]
            .iter()
            .map(|(a, b, c)| (*a, b.to_string(), c.iter().map(|x| x.to_string()).collect()))
            .collect(),
        },
        _ => unimplemented!(),
    }
}
