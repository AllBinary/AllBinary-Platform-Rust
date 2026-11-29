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
// package org.allbinary.data.tables.advertisement.campaign.internal
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::util::HashMap::HashMap;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::business::advertisement::campaign::AdvertisementCampaign::AdvertisementCampaign;
use crate::org::allbinary::business::advertisement::campaign::AdvertisementCampaignData::AdvertisementCampaignData;
use crate::org::allbinary::business::advertisement::campaign::AdvertisementCampaignInterface::AdvertisementCampaignInterface;
use crate::org::allbinary::business::advertisement::campaign::AdvertisementCampaigns::AdvertisementCampaigns;
use crate::org::allbinary::business::advertisement::campaign::AdvertisementCampaignsInterface::AdvertisementCampaignsInterface;
use crate::org::allbinary::business::context::modules::storefront::StoreFrontData::StoreFrontData;
use crate::org::allbinary::business::entry::EntryData::EntryData;
use crate::org::allbinary::business::init::db::UserDbInitInfo::UserDbInitInfo;
use crate::org::allbinary::business::time::TimeData::TimeData;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBean;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypeFactory::LogConfigTypeFactory;
use crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes;
use crate::java::lang::Exception::*;
use super::AdvertisementCampaignInternalEntityInterface::AdvertisementCampaignInternalEntityInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AdvertisementCampaignInternalEntity {
    pub base: AbSqlBean,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub tableName: String,
}

impl AdvertisementCampaignInternalEntityInterface for AdvertisementCampaignInternalEntity {
    fn delete(&mut self, mut value: String) { Self::delete(self, value) }
    fn insert(&mut self, mut values: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { Self::insert(self, values) }
    fn update(&mut self, mut updatedValues: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>>) { Self::update(self, updatedValues) }
}
impl crate::org::allbinary::data::tables::BasicDataTableInterface::BasicDataTableInterface for AdvertisementCampaignInternalEntity {
    fn createTable(&mut self) -> String { Self::createTable(self) }
    fn dropTable(&mut self) -> String { Self::dropTable(self) }
}

impl AdvertisementCampaignInternalEntity {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: AbSqlBean::new_struct(UserDbInitInfo::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn>>)),
            logUtil: None,
            tableName: String::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.tableName = String::from("adCampaignInternal");
        // super(...) is in the struct literal above
        { let java_arguments = (this.tableName.clone(),); this.setTableName(java_arguments.0) };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn delete(&mut self, mut value: String) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (({ let java_field = jcall!(StoreFrontData::getInstance()).NAME.clone(); java_field }).clone(), value.clone(),); self.base.deleteWhere2(java_arguments.0, java_arguments.1) };
            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).SQLLOGGING.clone(); java_field }).clone())) {
                jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).SUCCESS.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).delete.clone(); java_field }).clone());
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            if jcall!(unsafe { crate::org::allbinary::logic::communication::log::config::r#type::LogConfigTypes::LogConfigTypes_LOGGING.clone() }).contains(crate::java_into_object(({ let java_field = jcall!(LogConfigTypeFactory::getInstance()).SQLLOGGING.clone(); java_field }).clone())) {
                jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).FAILURE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).delete.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
            }
        }
    }
    

    pub fn getCampaignsInStore(&mut self, mut storeName: String) -> Option<Rc<RefCell<dyn AdvertisementCampaignsInterface>>> {
        let mut keysAndValues: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashMap();
        jcall!(keysAndValues).put(crate::java_into_object(({ let java_field = jcall!(StoreFrontData::getInstance()).NAME.clone(); java_field }).clone()), crate::java_into_object(storeName.clone()));
        let mut hashMapVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (keysAndValues.clone(),); self.base.getRows(java_arguments.0) };
        let mut vector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut size: i32 = jcall!(hashMapVector).size();
        for index in (0..size) {
            let mut hashMap: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>> = { let java_object = (jcall!(hashMapVector).get(index.clone())).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>>>().expect("ClassCastException").clone()) };
            if hashMap.is_some() {
                jcall!(vector).add(crate::java_into_object((AdvertisementCampaign::new(hashMap.clone())).clone().map(|reference| reference as Rc<RefCell<dyn AdvertisementCampaignInterface>>)));
            }
        }
        return (AdvertisementCampaigns::new(vector.clone())).clone().map(|reference| reference as Rc<RefCell<dyn AdvertisementCampaignsInterface>>);
    }
    

    pub fn get(&mut self, mut storeName: String, mut name: String) -> Option<Rc<RefCell<dyn AdvertisementCampaignInterface>>> {
        let mut keysAndValues: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashMap();
        jcall!(keysAndValues).put(crate::java_into_object(({ let java_field = jcall!(StoreFrontData::getInstance()).NAME.clone(); java_field }).clone()), crate::java_into_object(storeName.clone()));
        jcall!(keysAndValues).put(crate::java_into_object(({ let java_field = jcall!(AdvertisementCampaignData::getInstance()).NAME.clone(); java_field }).clone()), crate::java_into_object(name.clone()));
        let mut hashMap: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>> = { let java_arguments = (keysAndValues.clone(),); self.base.getRow(java_arguments.0) };
        if hashMap.is_some() {
            return (AdvertisementCampaign::new(hashMap.clone())).clone().map(|reference| reference as Rc<RefCell<dyn AdvertisementCampaignInterface>>);
        } else {
            return None;
        }
    }
    

    pub fn update(&mut self, mut updatedValues: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>>) {
        { let java_arguments = (({ let java_field = jcall!(jcall!(EntryData::getInstance()).getInstance()).ID.clone(); java_field }).clone(), { let java_object = (jcall!(updatedValues).get(crate::java_into_object(({ let java_field = jcall!(jcall!(EntryData::getInstance()).getInstance()).ID.clone(); java_field }).clone()))).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() }, updatedValues.clone(),); self.base.updateWhere3(java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn createTableStatement(&mut self) -> String {
        let mut entryData: Option<Rc<RefCell<EntryData>>> = jcall!(EntryData::getInstance()).getInstance();
        let mut advertisementCampaignData: Option<Rc<RefCell<AdvertisementCampaignData>>> = AdvertisementCampaignData::getInstance();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(({ let java_field = jcall!(self.sqlStrings).CREATE_TABLE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(self.getTableName());
        jcall!(stringBuffer).append(({ let java_field = jcall!(self.sqlStrings).START.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(entryData).ID.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_BIG_INT_UNSIGNED_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(StoreFrontData::getInstance()).NAME.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(advertisementCampaignData).NAME.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(advertisementCampaignData).DESCRIPTION.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_CHAR_COLUMN_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(advertisementCampaignData).CONFIG.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).BLOB_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(TimeData::getInstance()).START.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_BIG_INT_UNSIGNED_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(TimeData::getInstance()).END.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_BIG_INT_UNSIGNED_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(entryData).TIMECREATED.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_BIG_INT_UNSIGNED_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(entryData).LASTMODIFIED.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlTypeStrings).MAX_BIG_INT_UNSIGNED_NOT_NULL.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlStrings).PRIMARY_KEY.clone(); java_field }).clone()).append(({ let java_field = jcall!(entryData).ID.clone(); java_field }).clone()).append(({ let java_field = jcall!(self.sqlStrings).END.clone(); java_field }).clone());
        return jcall!(stringBuffer).toString();
    }
    

    pub fn createTable(&mut self) -> String {
        let mut returnStr: String = { let java_arguments = (self.createTableStatement(),); self.base.createTable(java_arguments.0) };
        return returnStr.clone();
    }
    

    pub fn dropTable(&mut self) -> String {
        return self.base.dropTable();
    }
    

    pub fn insert(&mut self, mut values: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        { let java_arguments = (values.clone(),); self.base.insert(java_arguments.0) };
    }
}
impl std::ops::Deref for AdvertisementCampaignInternalEntity {
    type Target = AbSqlBean;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AdvertisementCampaignInternalEntity {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::communication::sql::AbSqlBasic::AbSqlBasicDyn for AdvertisementCampaignInternalEntity {
    fn as_AbSqlBasic(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlBasic::AbSqlBasic { &self.base.base.base.base.base }
    fn as_AbSqlBasic_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlBasic::AbSqlBasic { &mut self.base.base.base.base.base }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBeanDyn for AdvertisementCampaignInternalEntity {
    fn as_AbSqlBean(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBean { &self.base }
    fn as_AbSqlBean_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlBean::AbSqlBean { &mut self.base }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlColumn::AbSqlColumnDyn for AdvertisementCampaignInternalEntity {
    fn as_AbSqlColumn(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlColumn::AbSqlColumn { &self.base.base.base }
    fn as_AbSqlColumn_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlColumn::AbSqlColumn { &mut self.base.base.base }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlRow::AbSqlRowDyn for AdvertisementCampaignInternalEntity {
    fn as_AbSqlRow(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlRow::AbSqlRow { &self.base.base }
    fn as_AbSqlRow_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlRow::AbSqlRow { &mut self.base.base }
    fn insert(&mut self, mut values: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { Self::insert(self, values) }
}
impl crate::org::allbinary::logic::communication::sql::AbSqlTable::AbSqlTableDyn for AdvertisementCampaignInternalEntity {
    fn as_AbSqlTable(&self) -> &crate::org::allbinary::logic::communication::sql::AbSqlTable::AbSqlTable { &self.base.base.base.base }
    fn as_AbSqlTable_mut(&mut self) -> &mut crate::org::allbinary::logic::communication::sql::AbSqlTable::AbSqlTable { &mut self.base.base.base.base }
    fn dropTable(&mut self) -> String { Self::dropTable(self) }
}


