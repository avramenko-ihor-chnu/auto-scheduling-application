use schedule::Faculty;
use schedule::FacultyDataWrapper;
use schedule::mock_data;

fn main() {
    let faculty_data: Vec<FacultyDataWrapper> = vec![
        mock_data::pull_data_from_faculty(
            Faculty::NauchnonaukovyiInstitutBiolohiiKhimiiTaBioresursiv,
        ),
        mock_data::pull_data_from_faculty(
            Faculty::NauchnonaukovyiInstitutFizykotekhnichnykhTaKompiuternykhNauk,
        ),
        mock_data::pull_data_from_faculty(Faculty::FakultetMatematykyTaInformatyky),
    ];

    // for mut x in faculty_data {
    //     x.schedule_init();
    //     x.schedule.random();
    // }
}
