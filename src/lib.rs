pub mod mock_data;
#[derive(Clone, Copy)]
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

#[derive(Clone, Copy)]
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

#[derive(Clone, Copy)]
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

#[derive(Clone, Copy)]
struct Lesson {
    name: &'static str,
    lesson_type: LessonType,
    lesson_scope: LessonScope,
}

#[derive(Clone, Copy)]
enum LessonType {
    Lecture,
    Laboratory,
    Practical,
}

#[derive(Clone, Copy)]
enum LessonScope {
    University,
    Faculty,
    Cathedra,
}

struct Classroom {
    number: u8,
    schedule: DoubleWeek,
    capacity: u16,
}

struct StudentGroup {
    number: u16,
    schedule: DoubleWeek,
    members: u8,
}

struct Teacher<'a> {
    name: String,
    schedule: DoubleWeek,
    specialization: TeacherSpecialization,
    cathedra: &'a str,
}

#[derive(Clone)]
pub enum TeacherSpecialization {
    Lecturer,
    Practician,
    LabAssistant,
}

pub enum Faculty {
    NauchnonaukovyiInstitutBiolohiiKhimiiTaBioresursiv,
    NauchnonaukovyiInstitutFizykotekhnichnykhTaKompiuternykhNauk,
    FakultetArkhitekturyBudivnytstvaTaDekoratyvnoPrykladnohoMystetstva,
    HeohrafichnyiFakultet,
    EkonomichnyiFakultet,
    FakultetInozemnykhMov,
    FakultetIstoriiPolitolohiiTaMizhnarodnykhVidnosyn,
    FakultetMatematykyTaInformatyky,
    FakultetPedahohikyPsykholohiiTaSotsialnoiRoboty,
    FakultetFizychnoiKulturySportuTaReabilitatsii,
    FilolohichnyiFakultet,
    IurydychnyiFakultet,
}

pub struct FacultyDataWrapper {
    pub vec_cathedra: Vec<String>, // Список каведер
    pub vec_discipline: Vec<(
        String, // Назва дисципліни
        u8,     // курс: 1,2,3,4
        // u8,     // семестр для викладання дисципліни; OPTIMIZE не потрібний семестр, так як факультету будуть відправлати данні окремо для кожного семестру
        String, // каведра від якою подається дисципліна; TODO валідація відповідності із отриманим списком кафедер
        String, // скоп дисципліни: кафедра, факультет, університет
    )>,
    pub vec_teachers: Vec<(
        String,                // Ім'я викладача
        String, // Кафедра на якій працює викладач; TODO валідація відповідності із отриманим списком кафедер
        TeacherSpecialization, // Спеціалізація викладача: Лектор, практик, лаборант
    )>,
    pub vec_student_groups: Vec<(
        u16,         // Номер групи: `101` для _1го_ курсу комп наук, `202` для _2го_ курсу для комп наук
        String, // Кафедра до якої належить група; TODO валідація відповідності із отриманим списком кафедер
        Vec<String>, // Список вибіркових дисциплін визначених для групи
    )>,
    // pub schedule: Option<[DoubleWeek; NUMBER_OF_WEEKS_IN_SEMESTER / 2 as usize]>,
}

// impl FacultyDataWrapper {
//     pub fn schedule_init(&mut self) -> () {
// TODO error handle
// self.schedule = Some([DoubleWeek::default(); NUMBER_OF_WEEKS_IN_SEMESTER / 2 as usize]) OPTIMIZE(???)
//     }
// }
