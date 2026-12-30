// 
// AllBinary Open License Version 1 
// Copyright (c) 2002 AllBinary 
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
// package org.allbinary.game.layer.capital
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::ag::layer::hud::basic::NumberStringHud::NumberStringHud;
use super::Capital::Capital;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HudCapital {
    pub base: Capital,
    pub capitalGraphic: Option<Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::NumberStringHud::NumberStringHudDyn>>>,
}


impl HudCapital {
    

    pub fn new_struct(mut moneyGraphic: Option<Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::NumberStringHud::NumberStringHudDyn>>>) -> Self {
        let mut this = Self {
            base: Capital::new_struct(),
            capitalGraphic: None,
        };
        this.capitalGraphic = moneyGraphic.clone();
        this
    }

    pub fn new(mut moneyGraphic: Option<Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::NumberStringHud::NumberStringHudDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(moneyGraphic)))))
    }
    

    pub fn removeMoney(&mut self, mut points: i32) {
        { let java_arguments = (points.clone(),); self.base.removeMoney(java_arguments.0) };
        jcall!(self.capitalGraphic).reduce(points.clone());
    }
    

    pub fn getTotalMoney(&mut self) -> i32 {
        return jcall!(self.capitalGraphic).get();
    }
    

    pub fn addMoney(&mut self, mut points: i32) {
        { let java_arguments = (points.clone(),); self.base.addMoney(java_arguments.0) };
        { let java_arguments = (points.clone(),); crate::org::allbinary::game::ag::layer::hud::basic::NumberStringHud::NumberStringHudDyn::add(jcall!(self.capitalGraphic), java_arguments.0) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HudCapital Capital ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HudCapital Capital ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Capital::default_struct(),
            capitalGraphic: None,
        }
    }
}
impl std::ops::Deref for HudCapital {
    type Target = Capital;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HudCapital {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::layer::capital::Capital::CapitalDyn for HudCapital {
    fn as_Capital(&self) -> &crate::org::allbinary::game::layer::capital::Capital::Capital { &self.base }
    fn as_Capital_mut(&mut self) -> &mut crate::org::allbinary::game::layer::capital::Capital::Capital { &mut self.base }
    fn getTotalMoney(&mut self) -> i32 { Self::getTotalMoney(self) }
    fn removeMoney(&mut self, mut points: i32) { Self::removeMoney(self, points) }
    fn addMoney(&mut self, mut points: i32) { Self::addMoney(self, points) }
}


