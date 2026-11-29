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
// package org.allbinary.business.context.modules.storefront.statistics.users
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct StoreFrontUsersStatisticsData {
    pub NAME: String,
    pub NUMBEROFUSERS: String,
}

pub static StoreFrontUsersStatisticsData_instance: crate::JavaStatic<Option<Rc<RefCell<StoreFrontUsersStatisticsData>>>> = crate::JavaStatic::new(|| StoreFrontUsersStatisticsData::new());

impl StoreFrontUsersStatisticsData {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NAME: String::new(),
            NUMBEROFUSERS: String::new(),
        };
        this.NAME = String::from("STOREFRONT_USERS_STATISTICS_NAME");
        this.NUMBEROFUSERS = String::from("STOREFRONT_USERS_STATISTICS_NUMBER_OF_USERS");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<StoreFrontUsersStatisticsData>>> {
        return StoreFrontUsersStatisticsData_instance.with(Clone::clone).clone();
    }
}

