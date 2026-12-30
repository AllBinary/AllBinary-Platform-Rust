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
// package org.allbinary.media.graphics.geography.map
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use super::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBase;
use super::GeographicMapCellHistory::GeographicMapCellHistory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GeographicMapCellHistoryProgress {
    pub base: GeographicMapCellHistoryProgressBase,
    pub totalVisitedArray: Vec<i32>,
    pub geographicMapCellHistoryArray: Vec<Option<Rc<RefCell<GeographicMapCellHistory>>>>,
}


impl GeographicMapCellHistoryProgress {
    

    pub fn new_struct(mut geographicMapCellHistoryArray: Vec<Option<Rc<RefCell<GeographicMapCellHistory>>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(geographicMapCellHistoryArray);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut geographicMapCellHistoryArray: Vec<Option<Rc<RefCell<GeographicMapCellHistory>>>>) {
        let this: &mut Self = self;
    this.base = GeographicMapCellHistoryProgressBase::new_struct();
        this.totalVisitedArray = ({ let java_field = jcall!(NullUtil::getInstance()).NULL_INT_ARRAY.clone(); java_field }).clone();
        this.geographicMapCellHistoryArray = crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistory::GeographicMapCellHistory_NULL_GEOGRPAHIC_MAP_HISTORY_ARRAY.with(Clone::clone).clone();
        this.geographicMapCellHistoryArray = geographicMapCellHistoryArray.clone();
        this.init();
    }

    pub fn new(mut geographicMapCellHistoryArray: Vec<Option<Rc<RefCell<GeographicMapCellHistory>>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(geographicMapCellHistoryArray);
        this
    }
    

    pub fn init(&mut self) {
        self.totalVisitedArray = { let java_value = (vec![0; ((self.geographicMapCellHistoryArray.len() as i32)) as usize]).clone(); java_value };
    }
    

    pub fn isAnyProgress(&mut self) -> bool {
        let mut isProgressing: bool = false;
        let mut size: i32 = (self.geographicMapCellHistoryArray.len() as i32).clone();
        let mut currentTotalVisited: i32 = 0;
        let mut totalVisited: i32 = 0;
        for index in (0..size) {
            totalVisited = { let java_value = (jcall!(self.geographicMapCellHistoryArray[(index) as usize]).getTotalVisited()).clone(); java_value };
            currentTotalVisited = { let java_value = (self.totalVisitedArray[(index) as usize]).clone(); java_value }.clone();
            if currentTotalVisited < totalVisited {
                isProgressing = true;
                { let java_index = (index) as usize; self.totalVisitedArray[java_index] = totalVisited.clone(); };
            }
        }
        return isProgressing.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GeographicMapCellHistoryProgress GeographicMapCellHistoryProgressBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GeographicMapCellHistoryProgress GeographicMapCellHistoryProgressBase ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBaseDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: GeographicMapCellHistoryProgressBase::default_struct(),
            totalVisitedArray: Vec::new(),
            geographicMapCellHistoryArray: Vec::new(),
        }
    }
}
impl std::ops::Deref for GeographicMapCellHistoryProgress {
    type Target = GeographicMapCellHistoryProgressBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GeographicMapCellHistoryProgress {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBaseDyn for GeographicMapCellHistoryProgress {
    fn as_GeographicMapCellHistoryProgressBase(&self) -> &crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBase { &self.base }
    fn as_GeographicMapCellHistoryProgressBase_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistoryProgressBase::GeographicMapCellHistoryProgressBase { &mut self.base }
    fn init(&mut self) { Self::init(self) }
    fn isAnyProgress(&mut self) -> bool { Self::isAnyProgress(self) }
}


