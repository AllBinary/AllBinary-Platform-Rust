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
// package org.allbinary.business.advertisement.search.category
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::AdvertisementCategoryInterface::AdvertisementCategoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasicAdvertisementCategory {
    pub categoryId: String,
}

impl AdvertisementCategoryInterface for BasicAdvertisementCategory {
    fn toString(&mut self) -> String { Self::toString(self) }
}

impl BasicAdvertisementCategory {
    

    pub fn new_struct(mut categoryId: String) -> Self {
        let mut this = Self {
            categoryId: String::new(),
        };
        this.categoryId = categoryId.clone();
        this
    }

    pub fn new(mut categoryId: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(categoryId))))
    }
    

    pub fn toString(&mut self) -> String {
        return self.categoryId.clone();
    }
}

