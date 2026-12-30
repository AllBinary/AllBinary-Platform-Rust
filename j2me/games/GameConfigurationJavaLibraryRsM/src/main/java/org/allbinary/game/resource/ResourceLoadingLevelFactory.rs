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
// package org.allbinary.game.resource
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::ResourceLoadingLevel::ResourceLoadingLevel;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ResourceLoadingLevelFactory {
    pub LOAD_EARLY: Option<Rc<RefCell<ResourceLoadingLevel>>>,
    pub LOAD_TOUCH: Option<Rc<RefCell<ResourceLoadingLevel>>>,
    pub LOAD_GAME: Option<Rc<RefCell<ResourceLoadingLevel>>>,
    pub LEVEL: Option<Rc<RefCell<ResourceLoadingLevel>>>,
    pub MAX_LEVEL: Option<Rc<RefCell<ResourceLoadingLevel>>>,
    pub LOAD_ALL: Option<Rc<RefCell<ResourceLoadingLevel>>>,
    pub RESOURCE_LOADING_LEVEL_ARRAY: Vec<Option<Rc<RefCell<ResourceLoadingLevel>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ResourceLoadingLevelFactory
impl crate::java::lang::JavaCycles::JavaTrace for ResourceLoadingLevelFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LOAD_EARLY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LOAD_TOUCH, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LOAD_GAME, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LEVEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MAX_LEVEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LOAD_ALL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.RESOURCE_LOADING_LEVEL_ARRAY, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LOAD_EARLY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LOAD_TOUCH);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LOAD_GAME);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LEVEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MAX_LEVEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LOAD_ALL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.RESOURCE_LOADING_LEVEL_ARRAY);
    }
}

pub static ResourceLoadingLevelFactory_instance: crate::JavaStatic<Option<Rc<RefCell<ResourceLoadingLevelFactory>>>> = crate::JavaStatic::new(|| ResourceLoadingLevelFactory::new());

impl ResourceLoadingLevelFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            LOAD_EARLY: None,
            LOAD_TOUCH: None,
            LOAD_GAME: None,
            LEVEL: None,
            MAX_LEVEL: None,
            LOAD_ALL: None,
            RESOURCE_LOADING_LEVEL_ARRAY: Vec::new(),
        };
        this.LOAD_EARLY = ResourceLoadingLevel::new(String::from("Load Early"), i32::MAX.clone());
        this.LOAD_TOUCH = ResourceLoadingLevel::new(String::from("Load Touch"), i32::MAX - 1);
        this.LOAD_GAME = ResourceLoadingLevel::new(String::from("Load Game"), i32::MAX - 2);
        this.LEVEL = ResourceLoadingLevel::new(String::from("Level"), i32::MAX - 99);
        this.MAX_LEVEL = ResourceLoadingLevel::new(String::from("Max Level"), i32::MAX - 100);
        this.LOAD_ALL = ResourceLoadingLevel::new(String::from("Load All"), -1);
        this.RESOURCE_LOADING_LEVEL_ARRAY = vec![this.LOAD_ALL.clone(), this.MAX_LEVEL.clone(), this.LEVEL.clone(), this.LOAD_GAME.clone(), this.LOAD_TOUCH.clone(), this.LOAD_EARLY.clone()];
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ResourceLoadingLevelFactory>>> {
        return ResourceLoadingLevelFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn getLevelString(&mut self, mut level: i32) -> String {
        for index in (0..(self.RESOURCE_LOADING_LEVEL_ARRAY.len() as i32)) {
            if level == jcall!(self.RESOURCE_LOADING_LEVEL_ARRAY[(index) as usize]).getLevel() {
                return jcall!(self.RESOURCE_LOADING_LEVEL_ARRAY[(index) as usize]).getName();
            }
        }
        return (level.clone()).to_string();
    }
}

