use plotters::prelude::*;

pub fn plot(x_elements: Vec<f64>, y_elements: Vec<f64>, y2_elements: Option<Vec<f64>>) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new("plotters-doc-data/0.png", (640, 480)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .caption("Iterations", ("sans-serif", 50).into_font())
        .margin(5)
        .x_label_area_size(30)
        .y_label_area_size(70)
        .build_cartesian_2d(x_elements[0]-1.0..x_elements[x_elements.len()-1]+1.0, y_elements.iter().copied().reduce(f64::min).unwrap_or(0.0)..y_elements.iter().copied().reduce(f64::max).unwrap_or(0.0))?;

    chart.configure_mesh().draw()?;

    chart
        .draw_series(LineSeries::new(
            (0..x_elements.len()).map(|i| (x_elements[i], y_elements[i])),
            &RED,
        ))?;
    
    match y2_elements {
        Some(y2_elements_real) => {
            chart
                .draw_series(LineSeries::new(
                    (0..x_elements.len()).map(|i| (x_elements[i], y2_elements_real[i])),
                    &BLUE,
                ))?;
        },
        None => {},
    }

    root.present()?;

    Ok(())
}