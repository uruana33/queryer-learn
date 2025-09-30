use crate::DataSet;
use anyhow::Result;
use polars::prelude::*;
use std::io::Cursor;

pub trait Load {
    type Error;
    fn load(self) -> Result<DataSet, Self::Error>;
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Loader {
    Csv(CsvLoader),
    // Json(JsonReader),
    // Parquet(ParquetReader),
    // Excel(ExcelReader),
    // Sqlite(SqliteReader),
}

#[derive(Debug, Default)]
pub struct CsvLoader(pub(crate) String);

impl Loader {
    pub fn load(self) -> Result<DataSet> {
        match self {
            Loader::Csv(loader) => loader.load(),
        }
    }
}

pub fn detect_connect(data: String) -> Loader {
    // TODO: 内容检测
    Loader::Csv(CsvLoader(data))
}

impl Load for CsvLoader {
    type Error = anyhow::Error;
    fn load(self) -> Result<DataSet, Self::Error> {
        let df = DataSet(
            CsvReader::new(Cursor::new(self.0))
                .infer_schema(Some(16))
                .finish()?,
        );
        Ok(df)
    }
}
