// 
// AllBinary Open License Version 1 
// Copyright (c) 2011 AllBinary 
//  
// By agreeing to this license you and any business entity you represent are 
// legally bound to the AllBinary Open License Version 1 legal agreement. 
//  
// You may obtain the AllBinary Open License Version 1 legal agreement from 
// AllBinary or the root directory of AllBinary's AllBinary Platform repository. 
//  
// Created By: Travis Berthelot 
//   
// Generated Code Do Not Modify
// package org.allbinary.data.tables.log
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::entry::EntryData::EntryData;
use crate::org::allbinary::business::init::db::LogDbInitInfo::LogDbInitInfo;
use crate::org::allbinary::logic::communication::http::request::AbeHttpRequestInfoData::AbeHttpRequestInfoData;
use crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBean;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use super::LogTableEntityInterface::LogTableEntityInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct LogTableEntity {
    pub base: AbSqlBean,
    pub tableName: String,
}

impl LogTableEntityInterface for LogTableEntity {
    fn deleteWhere(&mut self, mut key: String, mut value: String) { Self::deleteWhere2(self, key, value) }
    fn insert(&mut self, mut values: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { Self::insert(self, values) }
}
impl crate::org::allbinary::data::tables::BasicDataTableInterface::BasicDataTableInterface for LogTableEntity {
    fn createTable(&mut self) -> String { Self::createTable(self) }
    fn dropTable(&mut self) -> String { Self::dropTable(self) }
}

impl LogTableEntity {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: AbSqlBean::new_struct(LogDbInitInfo::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn>>)),
            tableName: String::new(),
        };
        this.tableName = String::from("log");
        // super(...) is in the struct literal above
        { let java_arguments = (this.tableName.clone(),); this.setTableName(java_arguments.0) };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn createTableStatement(&mut self) -> String {
        let mut abeHttpRequestInfoData: Option<Rc<RefCell<AbeHttpRequestInfoData>>> = AbeHttpRequestInfoData::getInstance();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(({ let java_field = jcall!(self.sqlStrings).CREATE_TABLE.clone(); java_field }).clone()).append(self.tableName.clone()).append(({ let java_field = jcall!(self.sqlStrings).START.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlStrings).ID.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(abeHttpRequestInfoData).HTTP_USER_AGENT.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(abeHttpRequestInfoData).REMOTE_HOST.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN.clone(); java_field }).clone()).append(({ let java_field = jcall!(abeHttpRequestInfoData).REMOTE_ADDRESS.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(abeHttpRequestInfoData).REQUEST_FILE_PATH.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(abeHttpRequestInfoData).REMOTE_PORT.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_INT_UNSIGNED_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(EntryData::getInstance()).TIMECREATED.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_BIG_INT_UNSIGNED_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlStrings).PRIMARY_KEY.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlStrings).ID.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlStrings).END.clone(); java_field }).clone());
        return jcall!(stringBuffer).toString();
    }
    

    pub fn createTable(&mut self) -> String {
        return { let java_arguments = (self.createTableStatement(),); self.base.createTable(java_arguments.0) };
    }
    

    pub fn deleteWhere2(&mut self, mut key: String, mut value: String) {
        { let java_arguments = (key.clone(), value.clone(),); self.base.deleteWhere2(java_arguments.0, java_arguments.1) };
    }
    

    pub fn insert(&mut self, mut values: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        { let java_arguments = (values.clone(),); self.base.insert(java_arguments.0) };
    }
    

    pub fn dropTable(&mut self) -> String {
        return self.base.dropTable();
    }
}
impl std::ops::Deref for LogTableEntity {
    type Target = AbSqlBean;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for LogTableEntity {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::communication::sql::AbSqlBasic::AbSqlBasicDyn for LogTableEntity {
    fn as_AbSqlBasic(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlBasic::AbSqlBasic { &self.base.base.base.base.base }
    fn as_AbSqlBasic_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlBasic::AbSqlBasic { &mut self.base.base.base.base.base }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBeanDyn for LogTableEntity {
    fn as_AbSqlBean(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBean { &self.base }
    fn as_AbSqlBean_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBean { &mut self.base }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlColumn::AbSqlColumnDyn for LogTableEntity {
    fn as_AbSqlColumn(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlColumn::AbSqlColumn { &self.base.base.base }
    fn as_AbSqlColumn_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlColumn::AbSqlColumn { &mut self.base.base.base }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlRow::AbSqlRowDyn for LogTableEntity {
    fn as_AbSqlRow(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlRow::AbSqlRow { &self.base.base }
    fn as_AbSqlRow_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlRow::AbSqlRow { &mut self.base.base }
    fn deleteWhere2(&mut self, mut key: String, mut value: String) { Self::deleteWhere2(self, key, value) }
    fn insert(&mut self, mut values: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { Self::insert(self, values) }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlTable::AbSqlTableDyn for LogTableEntity {
    fn as_AbSqlTable(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlTable::AbSqlTable { &self.base.base.base.base }
    fn as_AbSqlTable_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlTable::AbSqlTable { &mut self.base.base.base.base }
    fn dropTable(&mut self) -> String { Self::dropTable(self) }
}


