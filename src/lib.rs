#![allow(dead_code)]
// XXX all `unwrap()` is TEMP
use std::ops;

pub mod mock_data;
#[derive(Clone, Debug)]
struct Day {
    lesson1: Option<Lesson>,
    lesson2: Option<Lesson>,
    lesson3: Option<Lesson>,
    lesson4: Option<Lesson>,
    lesson5: Option<Lesson>,
    lesson6: Option<Lesson>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LessonIdentifier {
    Mon(u8),
    Tue(u8),
    Wed(u8),
    Thu(u8),
    Fri(u8),
    Sat(u8),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AdvancedLessonIdentifier {
    OddWeek(LessonIdentifier),
    EvenWeek(LessonIdentifier),
}

impl AdvancedLessonIdentifier {
    pub fn toggle(&self) -> Self {
        match self {
            AdvancedLessonIdentifier::OddWeek(lesson_identifier) => {
                AdvancedLessonIdentifier::EvenWeek(*lesson_identifier)
            }
            AdvancedLessonIdentifier::EvenWeek(lesson_identifier) => {
                AdvancedLessonIdentifier::OddWeek(*lesson_identifier)
            }
        }
    }

    pub fn intersect(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (AdvancedLessonIdentifier::OddWeek(l1), AdvancedLessonIdentifier::OddWeek(l2))
                if l1 == l2 =>
            {
                Some(*self)
            }
            (AdvancedLessonIdentifier::EvenWeek(l1), AdvancedLessonIdentifier::EvenWeek(l2))
                if l1 == l2 =>
            {
                Some(*self)
            }
            _ => None,
        }
    }
}

fn intersect_advanced_lessons(
    a: &[AdvancedLessonIdentifier],
    b: &[AdvancedLessonIdentifier],
) -> Vec<AdvancedLessonIdentifier> {
    let mut result = Vec::new();

    for item_a in a {
        for item_b in b {
            if let Some(intersected) = item_a.intersect(item_b) {
                if !result.contains(&intersected) {
                    result.push(intersected);
                }
            }
        }
    }

    result
}

impl<'a> ops::BitXor for &Day {
    type Output = Option<u8>;

    fn bitxor(self, rhs: Self) -> Self::Output {
        let left_lessons = self.enumerate();
        let right_lessons = rhs.enumerate();

        for i in 0..left_lessons.len() {
            match (left_lessons[i], right_lessons[i]) {
                (Some(_), Some(_)) => continue,
                (Some(_), None) => return Some(i as u8),
                (None, Some(_)) => return Some(i as u8),
                (None, None) => continue,
            }
        }
        None
    }
}

impl Day {
    fn enumerate(&self) -> [&Option<Lesson>; 6] {
        [
            &self.lesson1,
            &self.lesson2,
            &self.lesson3,
            &self.lesson4,
            &self.lesson5,
            &self.lesson6,
        ]
    }

    fn worth(&self) -> u8 {
        let lessons = self.enumerate();

        lessons
            .iter()
            .filter_map(|lesson| lesson.as_ref().map(|l| l.complexity))
            .sum()
    }

    fn get_free_space(&self) -> Option<Vec<u8>> {
        let lessons = self.enumerate();

        let mut all_free_lesson: Vec<u8> = Vec::new();

        for i in 0..lessons.len() {
            match lessons[i] {
                Some(_) => all_free_lesson.push(i as u8),
                None => continue,
            }
        }

        if all_free_lesson.is_empty() {
            return None;
        } else {
            return Some(all_free_lesson);
        }
    }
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

#[derive(Clone, Debug)]
struct Week {
    monday: Day,
    tuesday: Day,
    wednesday: Day,
    thursday: Day,
    friday: Day,
    saturday: Day,
}

impl Week {
    fn enumerate(&self) -> [&Day; 6] {
        [
            &self.monday,
            &self.thursday,
            &self.wednesday,
            &self.thursday,
            &self.friday,
            &self.saturday,
        ]
    }

    fn give_day_with_lowest_worth(&self) -> &Day {
        let days = self.enumerate();

        days.iter().min_by_key(|day| day.worth()).unwrap()
    }

    fn get_free_space(&self) -> Option<Vec<LessonIdentifier>> {
        let days = self.enumerate();

        let mut all_free_space: Vec<LessonIdentifier> = Vec::new();
        for d in 0..days.len() {
            match d {
                // TODO створити макрос для укоретшення обробки
                0 => match days[d].get_free_space() {
                    Some(lessons) => {
                        for l in lessons {
                            all_free_space.push(LessonIdentifier::Mon(l));
                        }
                    }
                    None => continue,
                },
                1 => match days[d].get_free_space() {
                    Some(lessons) => {
                        for l in lessons {
                            all_free_space.push(LessonIdentifier::Tue(l));
                        }
                    }
                    None => continue,
                },
                2 => match days[d].get_free_space() {
                    Some(lessons) => {
                        for l in lessons {
                            all_free_space.push(LessonIdentifier::Wed(l));
                        }
                    }
                    None => continue,
                },
                3 => match days[d].get_free_space() {
                    Some(lessons) => {
                        for l in lessons {
                            all_free_space.push(LessonIdentifier::Thu(l));
                        }
                    }
                    None => continue,
                },
                4 => match days[d].get_free_space() {
                    Some(lessons) => {
                        for l in lessons {
                            all_free_space.push(LessonIdentifier::Fri(l));
                        }
                    }
                    None => continue,
                },
                5 => match days[d].get_free_space() {
                    Some(lessons) => {
                        for l in lessons {
                            all_free_space.push(LessonIdentifier::Sat(l));
                        }
                    }
                    None => continue,
                },
                _ => unreachable!(),
            }
        }

        if all_free_space.is_empty() {
            None
        } else {
            Some(all_free_space)
        }
    }

    fn raw_put_lesson(&mut self, lesson: Lesson, lesson_identifier: LessonIdentifier) {
        // TODO Result<>
        match lesson_identifier {
            LessonIdentifier::Mon(l) => match l {
                0 => self.monday.lesson1 = Some(lesson),
                1 => self.monday.lesson2 = Some(lesson),
                2 => self.monday.lesson3 = Some(lesson),
                3 => self.monday.lesson4 = Some(lesson),
                4 => self.monday.lesson5 = Some(lesson),
                5 => self.monday.lesson6 = Some(lesson),
                _ => unreachable!(),
            },
            LessonIdentifier::Tue(l) => match l {
                0 => self.tuesday.lesson1 = Some(lesson),
                1 => self.tuesday.lesson2 = Some(lesson),
                2 => self.tuesday.lesson3 = Some(lesson),
                3 => self.tuesday.lesson4 = Some(lesson),
                4 => self.tuesday.lesson5 = Some(lesson),
                5 => self.tuesday.lesson6 = Some(lesson),
                _ => unreachable!(),
            },
            LessonIdentifier::Wed(l) => match l {
                0 => self.wednesday.lesson1 = Some(lesson),
                1 => self.wednesday.lesson2 = Some(lesson),
                2 => self.wednesday.lesson3 = Some(lesson),
                3 => self.wednesday.lesson4 = Some(lesson),
                4 => self.wednesday.lesson5 = Some(lesson),
                5 => self.wednesday.lesson6 = Some(lesson),
                _ => unreachable!(),
            },
            LessonIdentifier::Thu(l) => match l {
                0 => self.thursday.lesson1 = Some(lesson),
                1 => self.thursday.lesson2 = Some(lesson),
                2 => self.thursday.lesson3 = Some(lesson),
                3 => self.thursday.lesson4 = Some(lesson),
                4 => self.thursday.lesson5 = Some(lesson),
                5 => self.thursday.lesson6 = Some(lesson),
                _ => unreachable!(),
            },
            LessonIdentifier::Fri(l) => match l {
                0 => self.friday.lesson1 = Some(lesson),
                1 => self.friday.lesson2 = Some(lesson),
                2 => self.friday.lesson3 = Some(lesson),
                3 => self.friday.lesson4 = Some(lesson),
                4 => self.friday.lesson5 = Some(lesson),
                5 => self.friday.lesson6 = Some(lesson),
                _ => unreachable!(),
            },
            LessonIdentifier::Sat(l) => match l {
                0 => self.saturday.lesson1 = Some(lesson),
                1 => self.saturday.lesson2 = Some(lesson),
                2 => self.saturday.lesson3 = Some(lesson),
                3 => self.saturday.lesson4 = Some(lesson),
                4 => self.saturday.lesson5 = Some(lesson),
                5 => self.saturday.lesson6 = Some(lesson),
                _ => unreachable!(),
            },
        }
    }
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

#[derive(Clone, Debug)]
pub struct DoubleWeek {
    even_week: Week,
    odd_week: Week,
}

impl DoubleWeek {
    pub fn advanced_put_lesson_3(
        schedule1: &mut DoubleWeek,
        schedule2: &mut DoubleWeek,
        schedule3: &mut DoubleWeek,
        lesson: &Lesson,
        lesson_identifier: AdvancedLessonIdentifier,
    ) {
        /* TODO Result<> */
        // TEMP, TODO написати макрос який кладе завдання довільній кількості розкладів одночасно.
        // Такий макрос буде корисний для планування для загально-університетських вибіркових дисциплін
        match lesson_identifier {
            AdvancedLessonIdentifier::OddWeek(lesson_identifier) => {
                schedule1
                    .odd_week
                    .raw_put_lesson(lesson.clone(), lesson_identifier);
                schedule2
                    .odd_week
                    .raw_put_lesson(lesson.clone(), lesson_identifier);
                schedule3
                    .odd_week
                    .raw_put_lesson(lesson.clone(), lesson_identifier);
            }
            AdvancedLessonIdentifier::EvenWeek(lesson_identifier) => {
                schedule1
                    .even_week
                    .raw_put_lesson(lesson.clone(), lesson_identifier);
                schedule2
                    .even_week
                    .raw_put_lesson(lesson.clone(), lesson_identifier);
                schedule3
                    .even_week
                    .raw_put_lesson(lesson.clone(), lesson_identifier);
            }
        }
    }

    fn advanced_put_lesson(&mut self, lesson: Lesson, lesson_identifier: AdvancedLessonIdentifier) {
        match lesson_identifier {
            AdvancedLessonIdentifier::OddWeek(lesson_identifier) => {
                self.odd_week.raw_put_lesson(lesson, lesson_identifier)
            }
            AdvancedLessonIdentifier::EvenWeek(lesson_identifier) => {
                self.even_week.raw_put_lesson(lesson, lesson_identifier)
            }
        }
    }

    fn is_free(&self, lesson_identifier: &AdvancedLessonIdentifier) -> bool {
        match lesson_identifier {
            AdvancedLessonIdentifier::OddWeek(lesson_identifier) => {
                match self.odd_week.get_free_space() {
                    Some(l) => l.contains(lesson_identifier),
                    None => false,
                }
            }
            AdvancedLessonIdentifier::EvenWeek(lesson_identifier) => {
                match self.even_week.get_free_space() {
                    Some(l) => l.contains(lesson_identifier),
                    None => false,
                }
            }
        }
    }

    fn can_toggle(&self, lesson_identifier: &AdvancedLessonIdentifier) -> bool {
        self.is_free(lesson_identifier) && self.is_free(&lesson_identifier.toggle())
    }

    fn give_day_with_lowest_worth(&self) -> &Day {
        let weeks = [&self.even_week, &self.odd_week];

        weeks
            .iter()
            .map(|week| week.give_day_with_lowest_worth())
            .min_by_key(|day| day.worth())
            .unwrap()
    }

    fn advanced_get_free_space(&self) -> Option<Vec<AdvancedLessonIdentifier>> {
        let even_week_free_lessons = self.even_week.get_free_space();
        let odd_week_free_lessons = self.odd_week.get_free_space();

        let mut all_free_positions: Vec<AdvancedLessonIdentifier> = Vec::new();

        if let Some(lessons) = even_week_free_lessons {
            for l in lessons {
                all_free_positions.push(AdvancedLessonIdentifier::EvenWeek(l));
            }
        }
        if let Some(lessons) = odd_week_free_lessons {
            for l in lessons {
                all_free_positions.push(AdvancedLessonIdentifier::OddWeek(l));
            }
        }

        if all_free_positions.is_empty() {
            None
        } else {
            Some(all_free_positions)
        }
    }

    pub fn intersect(&self, rha: Self) -> Option<Vec<AdvancedLessonIdentifier>> {
        let left_free_lessons = self.advanced_get_free_space();
        let right_free_lessons = rha.advanced_get_free_space();

        match (left_free_lessons, right_free_lessons) {
            (Some(left), Some(right)) => {
                let mut intersection = Vec::new();
                for l in &left {
                    if right.contains(l) {
                        intersection.push(l.clone());
                    }
                }
                if intersection.is_empty() {
                    None
                } else {
                    Some(intersection)
                }
            }
            _ => None,
        }
    }
}

impl Default for DoubleWeek {
    fn default() -> Self {
        DoubleWeek {
            even_week: Week::default(),
            odd_week: Week::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub name: String,
    pub the_type: LessonType,
    pub is_mandatory: IsMandatory,
    pub times_per_week: u8, // 1 або 2
    pub complexity: u8, // TEMP placeholder для просунутішого визначення складності заняття. TODO визначення складності по кількості кредитів.
}
impl Lesson {
    fn get_ids(&self) -> Vec<u16> {
        let mut all_ids: Vec<u16> = Vec::new();

        match &self.is_mandatory {
            IsMandatory::Mandatory(lesson_scope) => match lesson_scope {
                LessonScope::University(items) => {
                    for i in items {
                        if !all_ids.contains(i) {
                            all_ids.push(*i);
                        }
                    }
                }
                LessonScope::Faculty(items) => {
                    for i in items {
                        if !all_ids.contains(i) {
                            all_ids.push(*i);
                        }
                    }
                }
                LessonScope::Cathedra(items) => {
                    for i in items {
                        if !all_ids.contains(i) {
                            all_ids.push(*i);
                        }
                    }
                }
            },
            IsMandatory::Elective(lesson_scope) => match lesson_scope {
                LessonScope::University(items) => {
                    for i in items {
                        if !all_ids.contains(i) {
                            all_ids.push(*i);
                        }
                    }
                }
                LessonScope::Faculty(items) => {
                    for i in items {
                        if !all_ids.contains(i) {
                            all_ids.push(*i);
                        }
                    }
                }
                LessonScope::Cathedra(items) => {
                    for i in items {
                        if !all_ids.contains(i) {
                            all_ids.push(*i);
                        }
                    }
                }
            },
        }

        all_ids
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LessonType {
    Lecture,
    Laboratory,
    Practical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LessonScope {
    University(Vec<u16>), // TODO обробка данних буде відрузнятися в залежності від скопу
    Faculty(Vec<u16>), // при скопі `кафедра` можна почато обробку як тільки отримав данні, інакше потріно очікувати данні з інших кафедер/факультетів.
    Cathedra(Vec<u16>), // чим ширший скоп, тим раніше уроки будуть вбудовані у графіку.
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum IsMandatory {
    Mandatory(LessonScope),
    Elective(LessonScope),
}

pub struct Classroom {
    id: u8,
    pub schedule: DoubleWeek,
    capacity: u16,
    the_type: ClassroomType,
}

impl Classroom {
    pub fn is_free(&self, les_id: &AdvancedLessonIdentifier) -> bool {
        if self
            .schedule
            .advanced_get_free_space()
            .unwrap()
            .contains(les_id)
        {
            return true;
        } else {
            return false;
        }
    }
}

enum ClassroomType {
    Lecture,    // Простора аудиторія для лекцій
    Laboratory, // Аудиторія забезпеченна комп'ютерами та/або іншим обладнанням для проведення лаболаторних занять
    Practical,  // Мала, не забезпечена, аудиторія для практичних занять
}

#[derive(Debug, Clone)]
pub struct StudentGroup {
    id: u16,
    pub schedule: DoubleWeek,
    num_members: u8,
}

#[derive(Debug, Clone)]
pub struct Teacher {
    name: String,
    pub schedule: DoubleWeek,
    specialization: Vec<TeacherSpecialization>,
    lessons: Vec<Lesson>,
}

impl Teacher {
    pub fn can_serve_id(&self, id: u16) -> bool {
        for l in &self.lessons {
            if l.get_ids().contains(&id) {
                return true;
            }
        }
        false
    }

    pub fn pop_lessons_to_be_served(
        &mut self,
        student_group: StudentGroup,
    ) -> Result<&Lesson, String> {
        let all_lessons_teach_can_serve_to_group = self.get_lessons_for_id(student_group.id);
        match all_lessons_teach_can_serve_to_group {
            Some(mut leson) => match leson.pop() {
                Some(l) => Ok(l),
                None => Err("Lesson colection exist but is empty".to_string()), // TODO так як ісунування пустої колекції не має сенсу, пуста колекція має бути замінена на `None`
            },
            None => Err("Got no lessons to serve".to_string()),
        }
    }

    pub fn get_lessons_for_id(&self, id: u16) -> Option<Vec<&Lesson>> {
        let mut all_lessons_for_id: Vec<&Lesson> = Vec::new();
        for lesson in &self.lessons {
            if lesson.get_ids().contains(&id) {
                all_lessons_for_id.push(lesson);
            }
        }
        if all_lessons_for_id.is_empty() {
            None
        } else {
            Some(all_lessons_for_id)
        }
    }

    pub fn get_groups_id(&self) -> Option<Vec<u16>> {
        let mut all_groups_id: Vec<u16> = Vec::new();
        for l in &self.lessons {
            match &l.is_mandatory {
                IsMandatory::Mandatory(lesson_scope) => match lesson_scope {
                    LessonScope::University(items) => {
                        for i in items {
                            if !all_groups_id.contains(&i) {
                                all_groups_id.push(*i);
                            }
                        }
                    }
                    LessonScope::Faculty(items) => {
                        for i in items {
                            if !all_groups_id.contains(&i) {
                                all_groups_id.push(*i);
                            }
                        }
                    }
                    LessonScope::Cathedra(items) => {
                        for i in items {
                            if !all_groups_id.contains(&i) {
                                all_groups_id.push(*i);
                            }
                        }
                    }
                },
                IsMandatory::Elective(lesson_scope) => match lesson_scope {
                    LessonScope::University(items) => {
                        for i in items {
                            if !all_groups_id.contains(&i) {
                                all_groups_id.push(*i);
                            }
                        }
                    }
                    LessonScope::Faculty(items) => {
                        for i in items {
                            if !all_groups_id.contains(&i) {
                                all_groups_id.push(*i);
                            }
                        }
                    }
                    LessonScope::Cathedra(items) => {
                        for i in items {
                            if !all_groups_id.contains(&i) {
                                all_groups_id.push(*i);
                            }
                        }
                    }
                },
            }
        }
        if all_groups_id.is_empty() {
            None
        } else {
            Some(all_groups_id)
        }
    }
}

#[derive(Debug, Clone)]
pub enum TeacherSpecialization {
    Lecturer,
    Practician,
    LabAssistant,
}

pub enum Faculty {
    // TEMP для 'mock-data', потім буде відбуватися читання з файлу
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

#[derive(Clone, Debug)]
pub struct Cathedra {
    pub name: String,
    pub teachers: Vec<Teacher>,
    pub student_groups: Vec<StudentGroup>,
}

impl Cathedra {
    pub fn serve_lesson(
        // FIXME `unwrap on None`
        lesson: &Lesson,
        teacher: &mut Teacher,
        student_group: &mut StudentGroup,
        all_classrooms: &[Classroom],
        number_of_students_for_lessson: u16,
    ) {
        let best_room = Cathedra::get_best_classroom_for_lessson_teacher_group(
            all_classrooms,
            teacher,
            student_group,
            number_of_students_for_lessson,
        );
        let intersection_of_all = intersect_advanced_lessons(
            &intersect_advanced_lessons(
                &teacher.schedule.advanced_get_free_space().unwrap(),
                &student_group.schedule.advanced_get_free_space().unwrap(),
            ),
            &best_room
                .unwrap()
                .schedule
                .advanced_get_free_space()
                .unwrap(),
        );
        match lesson.times_per_week {
            1 => {
                // HACK
                teacher
                    .schedule
                    .advanced_put_lesson(lesson.clone(), intersection_of_all[0]); // HACK тут беремо перший ліпший потім буду визначати найкращий варіант
                student_group
                    .schedule
                    .advanced_put_lesson(lesson.clone(), intersection_of_all[0]);
            }
            2 => {
                // HACK
                for i in 0..intersection_of_all.len() {
                    if teacher.schedule.can_toggle(&intersection_of_all[i])
                        && student_group.schedule.can_toggle(&intersection_of_all[i])
                    {
                        teacher
                            .schedule
                            .advanced_put_lesson(lesson.clone(), intersection_of_all[0]);
                        student_group
                            .schedule
                            .advanced_put_lesson(lesson.clone(), intersection_of_all[0]);
                        teacher
                            .schedule
                            .advanced_put_lesson(lesson.clone(), intersection_of_all[0].toggle());
                        student_group
                            .schedule
                            .advanced_put_lesson(lesson.clone(), intersection_of_all[0].toggle());
                    } else {
                        continue;
                    }
                }
            }
            _ => unreachable!(),
        }
    }

    fn get_best_classroom_for_lessson_teacher_group<'a>(
        all_classrooms: &'a [Classroom],
        teacher: &Teacher,
        student_group: &StudentGroup,
        number_of_students_for_lessson: u16,
    ) -> Result<&'a Classroom, String> {
        let all_rooms_big_enough = all_classrooms
            .iter()
            .filter(|room| room.capacity > number_of_students_for_lessson);
        let teach_and_student_free_space = intersect_advanced_lessons(
            &teacher.schedule.advanced_get_free_space().unwrap(),
            &student_group.schedule.advanced_get_free_space().unwrap(),
        );
        let classroom_with_beggest_schedule_intersection =
            all_rooms_big_enough.max_by_key(|room| {
                intersect_advanced_lessons(
                    &room.schedule.advanced_get_free_space().unwrap(),
                    &teach_and_student_free_space,
                )
                .len()
            });
        match &classroom_with_beggest_schedule_intersection {
            Some(room) => Ok(room),
            None => Err("No room to put lesson in".to_string()),
        }
    }

    pub fn get_student_number_for_lesson(
        &self,
        lesson: &Lesson,
        all_cathedras: &[Cathedra],
    ) -> u16 {
        let all_ids = lesson.get_ids();
        let mut result: u16 = 0;
        for id in all_ids {
            result += Cathedra::multi_cathedra_get_group_by_id(id, all_cathedras)
                .unwrap()
                .num_members as u16;
        }
        result
    }

    pub fn get_all_group_id(&self) -> Vec<u16> {
        let mut all_group_id: Vec<u16> = Vec::new();
        for s in &self.student_groups {
            if all_group_id.contains(&s.id) {
                continue;
            } else {
                all_group_id.push(s.id);
            }
        }

        all_group_id
    }

    pub fn get_teacher_by_lesson(&self, lesson: &Lesson) -> Result<&Teacher, String> {
        for t in &self.teachers {
            if t.lessons.contains(lesson) {
                return Ok(&t);
            }
        }
        Err("Did't found any teachers by lesson".to_string())
    }

    fn get_teacher_by_name(&self, name: &str) -> Option<&Teacher> {
        for t in &self.teachers {
            if t.name == name {
                return Some(&t);
            }
        }
        None
    }

    pub fn multi_cathedra_get_group_by_id(
        id: u16,
        all_cathedras: &[Cathedra],
    ) -> Option<&StudentGroup> {
        for cathedra in all_cathedras {
            let group = cathedra.get_group_by_id(id);
            match group {
                Some(l) => return Some(l),
                None => {
                    continue;
                }
            }
        }
        None
    }

    pub fn get_group_by_id(&self, id: u16) -> Option<&StudentGroup> {
        let all_groups = &self.student_groups;
        for ag in all_groups {
            if ag.id == id {
                return Some(ag);
            } else {
                continue;
            }
        }
        None
    }
}
