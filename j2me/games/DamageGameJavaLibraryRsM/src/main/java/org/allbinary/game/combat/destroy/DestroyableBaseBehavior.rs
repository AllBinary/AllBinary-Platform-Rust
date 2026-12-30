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
// package org.allbinary.game.combat.destroy
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::DestroyableInterface::DestroyableInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DestroyableBaseBehavior {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DestroyableBaseBehavior
impl crate::java::lang::JavaCycles::JavaTrace for DestroyableBaseBehavior {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static DestroyableBaseBehavior_instance: crate::JavaStatic<Option<Rc<RefCell<dyn DestroyableBaseBehaviorDyn>>>> = crate::JavaStatic::new(|| DestroyableBaseBehavior::new().map(|reference| reference as Rc<RefCell<dyn DestroyableBaseBehaviorDyn>>));
impl DestroyableInterface for DestroyableBaseBehavior {
    fn isDestroyed(&mut self) -> bool { Self::isDestroyed(self) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for DestroyableBaseBehavior {
    fn getName(&mut self) -> String { Self::getName(self) }
}

impl DestroyableBaseBehavior {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn DestroyableBaseBehaviorDyn>>> {
        return DestroyableBaseBehavior_instance.with(Clone::clone).clone();
    }
    

    pub fn getName(&mut self) -> String {
        return { let java_type: &str = &std::any::type_name::<Self>(); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } };
    }
    

    // throws Exception
    pub fn isDestroyed(&mut self) -> bool {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(CommonStrings::getInstance()).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    pub fn setDestroyed(&mut self, mut destroyed: bool) {
    }
}
pub trait DestroyableBaseBehaviorDyn: std::any::Any {
    fn as_DestroyableBaseBehavior(&self) -> &DestroyableBaseBehavior;
    fn as_DestroyableBaseBehavior_mut(&mut self) -> &mut DestroyableBaseBehavior;
    fn getName(&mut self) -> String { DestroyableBaseBehavior::getName(self.as_DestroyableBaseBehavior_mut()) }
    fn isDestroyed(&mut self) -> bool { DestroyableBaseBehavior::isDestroyed(self.as_DestroyableBaseBehavior_mut()) }
    fn setDestroyed(&mut self, mut destroyed: bool) { DestroyableBaseBehavior::setDestroyed(self.as_DestroyableBaseBehavior_mut(), destroyed) }
}
impl DestroyableBaseBehaviorDyn for DestroyableBaseBehavior {
    fn as_DestroyableBaseBehavior(&self) -> &DestroyableBaseBehavior { self }
    fn as_DestroyableBaseBehavior_mut(&mut self) -> &mut DestroyableBaseBehavior { self }
}


