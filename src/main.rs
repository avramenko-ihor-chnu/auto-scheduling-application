use schedule::mock_data;

fn main() {
    let mut uni_data = mock_data::get_data_from_cathedra(
        schedule::Faculty::FacultyOfMathematicsAndComputerScience,
    );
}
