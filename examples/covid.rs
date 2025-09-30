use anyhow::Result;
// use polars::prelude::*;
// use std::io::Cursor;
use queryer::query;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let url = "https://raw.githubusercontent.com/owid/covid-19-data/master/public/data/latest/owid-covid-latest.csv";

    // 使用 sql 从 URL 里获取数据
    let sql = format!(
        "SELECT location name, total_cases, new_cases, total_deaths, new_deaths \
        FROM {} where new_deaths >= 500 ORDER BY new_cases DESC",
        url
    );
    let df1 = query(sql).await?;
    println!("{:?}", df1);
    return Ok(());

    // let data = reqwest::get(url).await?.text().await?;
    // println!("data:{:?}", data);

    // 使用polars
    // let df = CsvReader::new(Cursor::new(data))
    //     .infer_schema(Some(16))
    //     .finish()?;

    // println!("xxxxxxx");

    // let filtered = df.filter(&df["new_deaths"].gt(500))?;
    // let selected = filtered.select((
    //     "location",
    //     "total_cases",
    //     "new_cases",
    //     "total_deaths",
    //     "new_deaths",
    // ))?;

    // // 逐列打印数据以避免段错误
    // for col_name in selected.get_column_names() {
    //     if let Ok(col) = selected.column(col_name) {
    //         println!("Column '{}': {:?}", col_name, col);
    //     }
    // }
    // println!("yyyyy");
    // Ok(())
}
