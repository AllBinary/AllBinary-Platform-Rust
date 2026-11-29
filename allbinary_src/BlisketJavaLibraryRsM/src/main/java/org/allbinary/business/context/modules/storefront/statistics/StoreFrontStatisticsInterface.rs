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
// package org.allbinary.business.context.modules.storefront.statistics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::context::modules::storefront::statistics::advertisements::StoreFrontAdvertisementsStatisticsInterface::StoreFrontAdvertisementsStatisticsInterface;
use crate::org::allbinary::business::context::modules::storefront::statistics::inventory::StoreFrontInventoryStatisticsInterface::StoreFrontInventoryStatisticsInterface;
use crate::org::allbinary::business::context::modules::storefront::statistics::orders::history::StoreFrontOrdersHistoryStatisticsInterface::StoreFrontOrdersHistoryStatisticsInterface;
use crate::org::allbinary::business::context::modules::storefront::statistics::users::StoreFrontUsersStatisticsInterface::StoreFrontUsersStatisticsInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait StoreFrontStatisticsInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    fn getAdvertisements(&mut self) -> Option<Rc<RefCell<dyn StoreFrontAdvertisementsStatisticsInterface>>>;
    

    fn getUsers(&mut self) -> Option<Rc<RefCell<dyn StoreFrontUsersStatisticsInterface>>>;
    

    fn getInventory(&mut self) -> Option<Rc<RefCell<dyn StoreFrontInventoryStatisticsInterface>>>;
    

    fn getOrders(&mut self) -> Option<Rc<RefCell<dyn StoreFrontOrdersHistoryStatisticsInterface>>>;
}


