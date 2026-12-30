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
// package org.allbinary.business.advertisement
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::rand::MyRandomFactory::MyRandomFactory;
use crate::org::allbinary::logic::system::security::licensing::LockedUtil::LockedUtil;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use super::AdvertisementProcessorInterface::AdvertisementProcessorInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Advertisements {
    pub bannerList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub pageList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub myRandomFactory: Option<Rc<RefCell<MyRandomFactory>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Advertisements
impl crate::java::lang::JavaCycles::JavaTrace for Advertisements {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.bannerList, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.pageList, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myRandomFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.bannerList);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.pageList);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myRandomFactory);
    }
}


impl Advertisements {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            bannerList: None,
            pageList: None,
            myRandomFactory: None,
        };
        this.bannerList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.pageList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.myRandomFactory = MyRandomFactory::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn addPage(&mut self, mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>) {
        if !jcall!(self.pageList).contains(crate::java::lang::JavaSelf::java_box_reference(advertisementProcessorInterface.clone())) {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(advertisementProcessorInterface.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.pageList), java_arguments.0) };
        }
    }
    

    pub fn startRandomPage(&mut self) {
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.pageList)) };
        if size > 0 {
            let mut random: i32 = jcall!(self.myRandomFactory).getAbsoluteNextInt(size.clone());
            let mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>> = { let erased = (jcall!(self.pageList).as_BasicArrayList_mut().objectArray[(random) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterface>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>) }) };
            { let java_arguments = (); crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn::start(jcall!(advertisementProcessorInterface)) };
        }
    }
    

    pub fn processRandomPage(&mut self) {
        if jcall!(LockedUtil::getInstance()).isLocked() {
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.pageList)) };
            if size > 0 {
                let mut random: i32 = jcall!(self.myRandomFactory).getAbsoluteNextInt(size.clone());
                let mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>> = { let erased = (jcall!(self.pageList).as_BasicArrayList_mut().objectArray[(random) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterface>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>) }) };
                jcall!(advertisementProcessorInterface).process();
            }
        }
    }
    

    pub fn stopAllPage(&mut self) {
        {
            let mut index: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.pageList)) };
            while { index -= 1; index } >= 0 {
            let mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>> = { let erased = (jcall!(self.pageList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterface>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>) }) };
            { let java_arguments = (); crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn::stop(jcall!(advertisementProcessorInterface)) };
            }
        }
    }
    

    pub fn addBanner(&mut self, mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>) {
        if !jcall!(self.bannerList).contains(crate::java::lang::JavaSelf::java_box_reference(advertisementProcessorInterface.clone())) {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(advertisementProcessorInterface.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.bannerList), java_arguments.0) };
        }
    }
    

    pub fn startAll(&mut self) {
        {
            let mut index: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.bannerList)) };
            while { index -= 1; index } >= 0 {
            let mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>> = { let erased = (jcall!(self.bannerList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterface>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>) }) };
            { let java_arguments = (); crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn::start(jcall!(advertisementProcessorInterface)) };
            }
        }
    }
    

    pub fn stopAllBanner(&mut self) {
        {
            let mut index: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.bannerList)) };
            while { index -= 1; index } >= 0 {
            let mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>> = { let erased = (jcall!(self.bannerList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterface>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>) }) };
            { let java_arguments = (); crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn::stop(jcall!(advertisementProcessorInterface)) };
            }
        }
    }
    

    pub fn getBanner(&mut self, mut index: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>> {
        let mut advertisementProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>> = { let erased = (jcall!(self.bannerList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterface>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::business::advertisement::AdvertisementProcessorInterface::AdvertisementProcessorInterfaceDyn>>) }) };
        return advertisementProcessorInterface.clone();
    }
    

    pub fn stopAll(&mut self) {
        self.stopAllBanner();
        self.stopAllPage();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            bannerList: None,
            pageList: None,
            myRandomFactory: None,
        }
    }
}

