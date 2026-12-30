pub mod stat;

use std::borrow::Cow;

use diesel::prelude::*;
use nghe_api::route::music_folder::add::Request as AddRequest;
use o2o::o2o;
use strum::FromRepr;
use uuid::Uuid;

pub use crate::schema::music_folders::{self, *};

#[repr(i16)]
#[derive(Debug, Clone, Copy, FromRepr, PartialEq, Eq, o2o, diesel::types::Enum)]
#[diesel(sql_type = diesel::sql_types::Int2)]
#[map_owned(nghe_api::filesystem::Type)]
pub enum FilesystemType {
    Local = 1,
    S3 = 2,
}

#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = music_folders, check_for_backend(crate::orm::Type))]
pub struct Data<'a> {
    pub path: Cow<'a, str>,
    #[diesel(column_name = fs_type)]
    pub ty: FilesystemType,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = music_folders, check_for_backend(crate::orm::Type))]
pub struct MusicFolder<'a> {
    pub id: Uuid,
    #[diesel(embed)]
    pub data: Data<'a>,
}

#[derive(Debug, Insertable, AsChangeset, o2o)]
#[from_ref(AddRequest)]
#[diesel(table_name = music_folders, check_for_backend(crate::orm::Type))]
pub struct Upsert<'a> {
    #[from(AddRequest| Some((&~).into()))]
    pub name: Option<Cow<'a, str>>,
    #[from(AddRequest| Some((&~).into()))]
    pub path: Option<Cow<'a, str>>,
    #[from(AddRequest| Some(~.into()))]
    #[diesel(column_name = fs_type)]
    pub ty: Option<FilesystemType>,
}

impl Data<'_> {
    pub fn into_owned(self) -> Data<'static> {
        Data { path: self.path.into_owned().into(), ty: self.ty }
    }
}

impl MusicFolder<'_> {
    pub fn into_owned(self) -> MusicFolder<'static> {
        MusicFolder { id: self.id, data: self.data.into_owned() }
    }
}

mod query {
    use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
    use diesel_async::RunQueryDsl;
    use uuid::Uuid;

    use super::{MusicFolder, music_folders};
    use crate::Error;
    use crate::database::Database;

    impl MusicFolder<'static> {
        pub async fn query(database: &Database, id: Uuid) -> Result<Self, Error> {
            music_folders::table
                .filter(music_folders::id.eq(id))
                .select(Self::as_select())
                .get_result(&mut database.get().await?)
                .await
                .map_err(Error::from)
        }
    }
}
