use home_energy_model::output::Output;
use home_energy_model::output_writer::SinkOutputWriter;
use home_energy_model::{CalculationResult, RunInput, run_project_from_input_file};
use lambda_runtime::{Error, LambdaEvent};
use serde_json::Value;

pub(crate) async fn function_handler(event: LambdaEvent<Value>) -> Result<Output, Error> {
    // Extract some useful information from the request
    let input = event.payload;

    let output_writer = SinkOutputWriter {};

    let CalculationResult { output, .. } = run_project_from_input_file(
        RunInput::Json(input),
        &output_writer,
        None,
        None,
        None,
        Default::default(),
        Default::default(),
    )?;

    Ok(output)
}
