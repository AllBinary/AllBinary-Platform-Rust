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
// package org.allbinary.business.init.db
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::java::lang::Exception::*;
use super::DbConnectionInfo::DbConnectionInfo;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//import org.allbinary.logic.communication.log.config.type.LogConfigTypes;
pub struct DbInitInfo {
    pub base: DbConnectionInfo,
}


impl DbInitInfo {
    

    pub fn new_struct(mut initFileName: String, mut read: bool) -> Self {
        let mut this = Self {
            base: DbConnectionInfo::new_struct(),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut initFileName: String, mut read: bool) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(initFileName, read))))
    }
    

    pub fn getUrl(&mut self) -> String {
        let mut url: String = self.base.getUrl();
        PreLogUtil::put(format!("{}{}", String::from("Url: "), url), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getUrl"));
        return url.clone();
    }
    

    // throws Exception
    // synchronized
    pub fn write(&mut self) {
    }
    

    // throws Exception
    // synchronized
    pub fn load(&mut self) {
    }
    

    // synchronized
    pub fn setHasRead(&mut self, mut value: bool) {
    }
}
impl std::ops::Deref for DbInitInfo {
    type Target = DbConnectionInfo;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DbInitInfo {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait DbInitInfoDyn: crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn {
    fn as_DbInitInfo(&self) -> &DbInitInfo;
    fn as_DbInitInfo_mut(&mut self) -> &mut DbInitInfo;
    fn write(&mut self) { DbInitInfo::write(self.as_DbInitInfo_mut()) }
    fn load(&mut self) { DbInitInfo::load(self.as_DbInitInfo_mut()) }
    fn setHasRead(&mut self, mut value: bool) { DbInitInfo::setHasRead(self.as_DbInitInfo_mut(), value) }
}
impl DbInitInfoDyn for DbInitInfo {
    fn as_DbInitInfo(&self) -> &DbInitInfo { self }
    fn as_DbInitInfo_mut(&mut self) -> &mut DbInitInfo { self }
}

impl crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn for DbInitInfo {
    fn as_DbConnectionInfo(&self) -> &crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo { &self.base }
    fn as_DbConnectionInfo_mut(&mut self) -> &mut crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo { &mut self.base }
}
impl crate::org::allbinary::business::init::db::DatabaseConnectionInfoInterface::DatabaseConnectionInfoInterface for DbInitInfo {
    fn getUrl(&mut self) -> String { Self::getUrl(self) }
    fn getJdbcDriver(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getJdbcDriver(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getName(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getName(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getUserName(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getUserName(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getPassword(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getPassword(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getHost(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getHost(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getSchema(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getSchema(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getServer(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getServer(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getPort(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getPort(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn setJdbcDriver(&mut self, p1: String) { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::setJdbcDriver(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self), p1) }
    fn setName(&mut self, p1: String) { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::setName(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self), p1) }
    fn setUserName(&mut self, p1: String) { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::setUserName(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self), p1) }
    fn setPassword(&mut self, p1: String) { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::setPassword(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self), p1) }
    fn setSchema(&mut self, p1: String) { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::setSchema(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self), p1) }
    fn setServer(&mut self, p1: String) { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::setServer(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self), p1) }
    fn setPort(&mut self, p1: String) { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::setPort(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self), p1) }
    fn getUserNameKey(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getUserNameKey(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
    fn getPasswordKey(&mut self) -> String { crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfo::getPasswordKey(crate::org::allbinary::business::init::db::DbConnectionInfo::DbConnectionInfoDyn::as_DbConnectionInfo_mut(self)) }
}


