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
// package org.allbinary.game.health
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use super::HealthInterface::HealthInterface;
use super::HealthListenerInterface::HealthListenerInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Health {
    pub health: i32,
    pub maxHealth: i32,
    pub healthListenerInterface: Option<Rc<RefCell<dyn HealthListenerInterface>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Health
impl crate::java::lang::JavaCycles::JavaTrace for Health {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.healthListenerInterface, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.healthListenerInterface);
    }
}

pub static Health_NULL_HEALTH: crate::JavaStatic<Option<Rc<RefCell<Health>>>> = crate::JavaStatic::new(|| Health::new(0));
pub static Health_NAME: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Health Resource"));
pub static Health_HEALTH_LABEL: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Health: "));
pub static Health_MAX_HEALTH_LABEL: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(" Max: "));
impl HealthInterface for Health {
    fn isAlive(&mut self) -> bool { Self::isAlive(self) }
    fn damage(&mut self, mut ahealth: i32) { Self::damage(self, ahealth) }
    fn heal(&mut self, mut ahealth: i32) { Self::heal(self, ahealth) }
    fn healMax(&mut self) { Self::healMax(self) }
    fn getMaxHealth(&mut self) -> i32 { Self::getMaxHealth(self) }
    fn setMaxHealth(&mut self, mut maxHealth: i32) { Self::setMaxHealth(self, maxHealth) }
    fn getHealth(&mut self) -> i32 { Self::getHealth(self) }
    fn addListener(&mut self, mut healthGraphic: Option<Rc<RefCell<dyn HealthListenerInterface>>>) { Self::addListener(self, healthGraphic) }
}

impl Health {
    // The HUD reads the health and owning layer. Deliver changes after the current update has released both.
    pub fn notify_after_update(listener: Option<Rc<RefCell<dyn HealthListenerInterface>>>) {
        thread_local! {
            static PENDING: RefCell<Vec<Rc<RefCell<dyn HealthListenerInterface>>>> = RefCell::new(Vec::new());
        }
        if let Some(listener) = listener {
            PENDING.with(|pending| {
                let mut pending = pending.borrow_mut();
                if !pending.iter().any(|other| Rc::ptr_eq(other, &listener)) { pending.push(listener); }
            });
        } else {
            let changes = PENDING.with(|pending| std::mem::take(&mut *pending.borrow_mut()));
            for listener in changes { listener.borrow_mut().onHealthChange(); }
        }
    }

    

    pub fn new_struct(mut maxHealth: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(maxHealth);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut maxHealth: i32) {
        let this: &mut Self = self;
        this.healthListenerInterface = crate::org::allbinary::game::health::NullHealthListener::NullHealthListener_NULL_HEALTH_LISTENER.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::health::HealthListenerInterface::HealthListenerInterface>>);
        { let java_arguments = (maxHealth.clone(),); this.setMaxHealth(java_arguments.0) };
        { let java_arguments = (maxHealth.clone(),); this.setHealth(java_arguments.0) };
    }

    pub fn new(mut maxHealth: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(maxHealth);
        this
    }
    

    pub fn heal(&mut self, mut ahealth: i32) {
        let mut newHealth: i32 = self.getHealth() + ahealth;
        if newHealth > self.getMaxHealth() {
            { let java_arguments = ({ let java_argument = self.getMaxHealth(); java_argument },); self.setHealth(java_arguments.0) };
        } else {
            self.setHealth(newHealth.clone());
        }
    }
    

    pub fn healMax(&mut self) {
        { let java_arguments = ({ let java_argument = self.getMaxHealth(); java_argument },); self.setHealth(java_arguments.0) };
    }
    

    pub fn isDamaged(&mut self) -> bool {
        if ({ let java_value = self.getHealth(); java_value }) != self.getMaxHealth() {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn damage(&mut self, mut ahealth: i32) {
        if ahealth < 0 {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(String::from("******* Trying to heal when damaging. Damage: "));
            jcall!(stringBuffer).appendint(ahealth.clone());
            { let java_receiver = stringBuffer.clone(); let java_arguments = (({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone(),); jcall!(java_receiver).append(java_arguments.0); };
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = self.toString(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            ForcedLogUtil::log(jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
            return;
        }
        let mut health: i32 = self.getHealth() - ahealth;
        self.setHealth(health.clone());
    }
    

    pub fn isAlive(&mut self) -> bool {
        if self.getHealth() <= 0 {
            return false;
        } else {
            return true;
        }
    }
    

    pub fn getMaxHealth(&mut self) -> i32 {
        return self.maxHealth.clone();
    }
    

    pub fn setMaxHealth(&mut self, mut maxHealth: i32) {
        self.maxHealth = maxHealth.clone();
    }
    

    pub fn setHealth(&mut self, mut health: i32) {
        if health > self.getMaxHealth() {
            self.health = self.getMaxHealth();
        } else if health < 0 {
            self.health = 0;
        } else {
            self.health = health.clone();
        }
        if !crate::java::lang::JavaSelf::java_is_null(&(self.healthListenerInterface)) {
            Self::notify_after_update(self.healthListenerInterface.clone());
        }
    }
    

    pub fn getHealth(&mut self) -> i32 {
        return self.health.clone();
    }
    

    pub fn addListener(&mut self, mut healthGraphic: Option<Rc<RefCell<dyn HealthListenerInterface>>>) {
        self.healthListenerInterface = healthGraphic.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(Health_HEALTH_LABEL.with(Clone::clone).clone());
        jcall!(stringBuffer).appendint(self.health.clone());
        jcall!(stringBuffer).append(Health_MAX_HEALTH_LABEL.with(Clone::clone).clone());
        jcall!(stringBuffer).appendint(self.maxHealth.clone());
        return jcall!(stringBuffer).toString();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn HealthInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn HealthInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Health ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            health: 0,
            maxHealth: 0,
            healthListenerInterface: None,
        }
    }
}

