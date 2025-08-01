#![allow(dead_code)]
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
struct DoubleWeek {
    even_week: Week,
    odd_week: Week,
}

impl DoubleWeek {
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

    fn give_day_with_lowest_worth(&self) -> &Day {
        let weeks = [&self.even_week, &self.odd_week];

        weeks
            .iter()
            .map(|week| week.give_day_with_lowest_worth())
            .min_by_key(|day| day.worth())
            .unwrap()
    }

    fn get_free_space(&self) -> Option<Vec<AdvancedLessonIdentifier>> {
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
        let left_free_lessons = self.get_free_space();
        let right_free_lessons = rha.get_free_space();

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

#[derive(Clone, Debug)]
struct Lesson {
    name: String,
    the_type: LessonType,
    is_mandatory: IsMandatory,
    times_per_week: u8, // 1 або 2
    complexity: u8, // TEMP placeholder для просунутішого визначення складності заняття. TODO визначення складності по кількості кредитів.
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

#[derive(Clone, Debug)]
enum LessonType {
    Lecture,
    Laboratory,
    Practical,
}

#[derive(Clone, Debug)]
enum LessonScope {
    University(Vec<u16>), // TODO обробка данних буде відрузнятися в залежності від скопу
    Faculty(Vec<u16>), // при скопі `кафедра` можна почато обробку як тільки отримав данні, інакше потріно очікувати данні з інших кафедер/факультетів.
    Cathedra(Vec<u16>), // чим ширший скоп, тим раніше уроки будуть вбудовані у графіку.
}

#[derive(Clone, Debug)]
enum IsMandatory {
    Mandatory(LessonScope),
    Elective(LessonScope),
}

pub struct Classroom {
    id: u8,
    schedule: DoubleWeek,
    capacity: u16,
    the_type: ClassroomType,
}

impl Classroom {
    pub fn is_free(&self, les_id: &AdvancedLessonIdentifier) -> bool {
        if self.schedule.get_free_space().unwrap().contains(les_id) {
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

#[derive(Debug)]
struct StudentGroup {
    id: u16,
    schedule: DoubleWeek,
    num_members: u8,
}

#[derive(Debug)]
struct Teacher {
    name: String,
    schedule: DoubleWeek,
    specialization: Vec<TeacherSpecialization>,
    lessons: Vec<Lesson>,
}

#[derive(Debug)]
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

#[derive(Debug)]
pub struct Cathedra {
    name: String,
    teachers: Vec<Teacher>,
    student_groups: Vec<StudentGroup>,
}

impl Cathedra {
    fn get_all_group_id(&self) -> Vec<u16> {
        let mut all_group_id: Vec<u16> = Vec::new();
        for s in &self.student_groups {
            all_group_id.push(s.id);
        }

        all_group_id
    }

    fn get_teacher_by_name(&self, name: &str) -> Option<&Teacher> {
        for t in &self.teachers {
            if t.name == name {
                return Some(&t);
            }
        }
        None
    }

    fn get_all_id_teacher_can_handle(&self, name: &str) -> Option<Vec<u16>> {
        let mut all_id_teacher_can_handle: Vec<u16> = Vec::new();
        let teacher = self.get_teacher_by_name(name).unwrap();
        for l in &teacher.lessons {
            match &l.is_mandatory {
                IsMandatory::Mandatory(lesson_scope) => match lesson_scope {
                    LessonScope::University(items) => {
                        for i in items {
                            if !all_id_teacher_can_handle.contains(&i) {
                                all_id_teacher_can_handle.push(*i);
                            }
                        }
                    }
                    LessonScope::Faculty(items) => {
                        for i in items {
                            if !all_id_teacher_can_handle.contains(&i) {
                                all_id_teacher_can_handle.push(*i);
                            }
                        }
                    }
                    LessonScope::Cathedra(items) => {
                        for i in items {
                            if !all_id_teacher_can_handle.contains(&i) {
                                all_id_teacher_can_handle.push(*i);
                            }
                        }
                    }
                },
                IsMandatory::Elective(lesson_scope) => match lesson_scope {
                    LessonScope::University(items) => {
                        for i in items {
                            if !all_id_teacher_can_handle.contains(&i) {
                                all_id_teacher_can_handle.push(*i);
                            }
                        }
                    }
                    LessonScope::Faculty(items) => {
                        for i in items {
                            if !all_id_teacher_can_handle.contains(&i) {
                                all_id_teacher_can_handle.push(*i);
                            }
                        }
                    }
                    LessonScope::Cathedra(items) => {
                        for i in items {
                            if !all_id_teacher_can_handle.contains(&i) {
                                all_id_teacher_can_handle.push(*i);
                            }
                        }
                    }
                },
            }
        }
        if all_id_teacher_can_handle.is_empty() {
            None
        } else {
            Some(all_id_teacher_can_handle)
        }
    }

    fn get_group_by_id(&self, id: u16) -> Option<&StudentGroup> {
        let all_groups = &self.student_groups;
        for ag in all_groups {
            if ag.id == id {
                Some(ag);
            } else {
                continue;
            }
        }
        None
    }
}
