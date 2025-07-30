#![allow(dead_code)]
pub mod mock_data;
struct Day {
    lesson1: Option<Lesson>,
    lesson2: Option<Lesson>,
    lesson3: Option<Lesson>,
    lesson4: Option<Lesson>,
    lesson5: Option<Lesson>,
    lesson6: Option<Lesson>,
}

impl Default for Day {
    fn default() -> Self {
        Day {
            lesson1: None,
            lesson2: None,
            lesson3: None,
            lesson4: None,
            lesson5: None,
            lesson6: None,
        }
    }
}

struct Week {
    monday: Day,
    tuesday: Day,
    wednesday: Day,
    thursday: Day,
    friday: Day,
    saturday: Day,
}

impl Default for Week {
    fn default() -> Self {
        Week {
            monday: Day::default(),
            tuesday: Day::default(),
            wednesday: Day::default(),
            thursday: Day::default(),
            friday: Day::default(),
            saturday: Day::default(),
        }
    }
}

struct DoubleWeek {
    even_week: Week,
    odd_week: Week,
}

impl Default for DoubleWeek {
    fn default() -> Self {
        DoubleWeek {
            even_week: Week::default(),
            odd_week: Week::default(),
        }
    }
}

pub static NUMBER_OF_WEEKS_IN_SEMESTER: usize = 12; // TODO читати значиння з конфігу

struct Lesson {
    name: String,
    the_type: LessonType,
    is_mandatory: IsMandatory,
    times_per_week: u8, // 1 або 2
    complexity: u8, // TEMP placeholder для присунішого визначення складності заняття. TODO визначення складності по кількості кредитів.
                    // 2 - легка складність, 3 - середня, 4 - висока
}

enum LessonType {
    Lecture,
    Laboratory,
    Practical,
}

enum LessonScope {
    University(Vec<u16>), // TODO обробка данних буде відрузнятися в залежності від скопу
    Faculty(Vec<u16>), // при скопі `кафедра` можна почато обробку як тільки отримав данні, інакше потріно очікувати данні з інших кафедер/факультетів.
    Cathedra(Vec<u16>), // чим ширший скоп, тим раніше уроки будуть вбудовані у графіку.
}

enum IsMandatory {
    Mandatory(LessonScope),
    Elective(LessonScope),
}

struct Classroom {
    id: u8,
    schedule: DoubleWeek,
    capacity: u16,
    the_type: ClassroomType,
}

enum ClassroomType {
    Lecture,    // Простора аудиторія для лекцій
    Laboratory, // Аудиторія забезпеченна комп'ютерами та/або іншим обладнанням для проведення лаболаторних занять
    Practical,  // Мала, не забезпечена, аудиторія для практичних занять
}

struct StudentGroup {
    id: u16,
    schedule: DoubleWeek,
    num_members: u8,
}

struct Teacher {
    name: String,
    schedule: DoubleWeek,
    specialization: Vec<TeacherSpecialization>,
    lessons: Vec<Lesson>,
}

pub enum TeacherSpecialization {
    Lecturer,
    Practician,
    LabAssistant,
}

pub enum Faculty {
    ScientificInstituteOfBiologyChemistryAndBioresources,
    ScientificInstituteOfPhysicalTechnicalAndComputerSciences,
    FacultyOfArchitectureConstructionAndDecorativeAppliedArts,
    GeographicalFaculty,
    FacultyOfEconomics,
    FacultyOfForeignLanguages,
    FacultyOfHistoryPoliticalScienceAndInternationalRelations,
    FacultyOfMathematicsAndComputerScience,
    FacultyOfPedagogyPsychologyAndSocialWork,
    FacultyOfPhysicalCultureSportsAndRehabilitation,
    PhilologicalFaculty,
    FacultyOfLaw,
}

pub enum Subject {
    Lecture,
    Laboratory,
}

pub struct Cathedra {
    name: String,
    teachers: Vec<Teacher>,
    student_groups: Vec<StudentGroup>,
}
