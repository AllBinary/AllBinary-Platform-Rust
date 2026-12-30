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
// package org.allbinary.input.motion.button
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchButtonFactory {
    pub LIST: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub savedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub saved: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchButtonFactory
impl crate::java::lang::JavaCycles::JavaTrace for TouchButtonFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LIST, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.savedList, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LIST);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.savedList);
    }
}

pub static TouchButtonFactory_SINGLETON: crate::JavaStatic<Option<Rc<RefCell<TouchButtonFactory>>>> = crate::JavaStatic::new(|| TouchButtonFactory::new());

impl TouchButtonFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TouchButtonFactory>>> {
        return TouchButtonFactory_SINGLETON.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            LIST: None,
            list: None,
            savedList: None,
            saved: false,
        };
        this.LIST = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance();
        this.list = this.LIST.clone();
        this.savedList = this.LIST.clone();
        this.saved = false;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn defaultList(&mut self) {
        self.list = self.LIST.clone();
        { let java_arguments = (false, self.LIST.clone(),); self.toggle(java_arguments.0, java_arguments.1) };
    }
    

    // synchronized
    pub fn toggle(&mut self, mut save: bool, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        if !match (&list, &jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.savedList = list.clone();
            if !self.saved {
                self.list = self.savedList.clone();
            }
        } else {
            if save {
                if !self.saved {
                    self.saved = true;
                    self.savedList = self.list.clone();
                    self.list = self.LIST.clone();
                } else {
                }
            } else {
                self.list = self.savedList.clone();
                self.saved = false;
            }
        }
    }
    

    // throws Exception
    pub fn setList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        if list.is_none() {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("Null List"))));
        }
        self.list = list.clone();
    }
    

    pub fn getList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.list.clone();
    }
}

