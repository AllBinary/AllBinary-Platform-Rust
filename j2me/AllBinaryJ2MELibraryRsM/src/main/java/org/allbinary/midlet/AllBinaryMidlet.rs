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
// package org.allbinary.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Command::Command;
use crate::javax::microedition::lcdui::CommandListener::CommandListener;
use crate::javax::microedition::lcdui::Display::Display;
use crate::javax::microedition::lcdui::Displayable::Displayable;
use crate::javax::microedition::lcdui::NullCanvas::NullCanvas;
use crate::javax::microedition::midlet::MIDlet::MIDlet;
use crate::javax::microedition::midlet::MIDletStateChangeException::MIDletStateChangeException;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::system::Memory::Memory;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryMidlet {
    pub base: MIDlet,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub SET_DISPLAY: String,
    pub SETTING_: String,
    pub _DISPLAY_: String,
    pub SETTING_NO_TITLE: String,
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub midletDestroyed: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryMidlet
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryMidlet {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
    }
}

pub static mut AllBinaryMidlet_NULL_ALLBINARY_MIDLET: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());
impl CommandListener for AllBinaryMidlet {
    fn commandAction(&mut self, mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut displayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) { Self::commandAction(self, command, displayable) }
}

impl AllBinaryMidlet {
    

    pub fn getNullInstance() -> Option<Rc<RefCell<dyn AllBinaryMidletDyn>>> {
        if match (&unsafe { AllBinaryMidlet_NULL_ALLBINARY_MIDLET.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *AllBinaryMidlet_NULL_ALLBINARY_MIDLET = crate::java_into_object(AllBinaryMidlet::new()) };
        }
        return { let erased = (unsafe { AllBinaryMidlet_NULL_ALLBINARY_MIDLET.clone() }).clone(); erased.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn AllBinaryMidletDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidlet>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn AllBinaryMidletDyn>>) }) };
    }
    

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
    this.base.init_struct();
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.SET_DISPLAY = String::from("setDisplay");
        this.SETTING_ = String::from("Setting: ");
        this._DISPLAY_ = String::from(" Display: ");
        this.SETTING_NO_TITLE = String::from("Setting: No Title, Display: ");
        this.hashtable = jcall!(StdUtil::getInstance()).createHashtable();
        jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("AllBinaryMidlet::AllBinaryMidlet"));
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    pub fn setDisplay(&mut self, mut newDisplay: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) {
        let mut title: String = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        if !match (&newDisplay, &crate::javax::microedition::lcdui::NullCanvas::NullCanvas_NULL_CANVAS.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            title = { let java_value = (jcall!(newDisplay).getTitle()).clone(); java_value };
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(self.SETTING_.clone()).append(title.clone()).append(self._DISPLAY_.clone()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(newDisplay.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.SET_DISPLAY.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        let mut display: Option<Rc<RefCell<Display>>> = { let java_arguments = (); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::getDisplay(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        crate::javax::microedition::lcdui::Display::Display::setCurrentOnReference((display).clone(), newDisplay.clone());
    }
    

    pub fn getDisplay(&mut self) -> Option<Rc<RefCell<Display>>> {
        return Display::getDisplay(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
    }
    

    pub fn getCurrentDisplayable(&mut self) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> {
        return jcall!(Display::getDisplay(crate::java::lang::JavaSelf::java_self::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)))).getCurrent();
    }
    

    pub fn setDestroyed(&mut self, mut destroyed: bool) {
        self.midletDestroyed = destroyed.clone();
    }
    

    pub fn isDestroyed(&mut self) -> bool {
        return self.midletDestroyed.clone();
    }
    

    // throws MIDletStateChangeException
    pub fn startApp(&mut self) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn pauseApp(&mut self) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn destroyAppInRunnable(&mut self, mut unconditional: bool, mut isProgress: bool) {
    }
    

    pub fn destroyApp(&mut self, mut unconditional: bool) {
        let mut METHOD_NAME: String = String::from("AllBinaryMidlet::destroyApp");
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
            PreLogUtil::put(Memory::getInfo(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone());
            { let java_arguments = (true,); crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn::setDestroyed(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), METHOD_NAME.clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn setStartStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(hashtable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setStartStateHashtable"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.hashtable = hashtable.clone();
    }
    

    // throws Exception
    pub fn getStartStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java_into_object(self.hashtable.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getStartStateHashtable"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        return self.hashtable.clone();
    }
    

    // throws Exception
    pub fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("getStateHashtable"));
        return ({ let java_field = jcall!(StdUtil::getInstance()).NULL_TABLE.clone(); java_field }).clone();
    }
    

    pub fn commandAction(&mut self, mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut displayable: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn CommandListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn CommandListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::midlet::AllBinaryMidlet::AllBinaryMidletDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryMidlet MIDlet ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: MIDlet::default_struct(),
            logUtil: None,
            commonStrings: None,
            SET_DISPLAY: String::new(),
            SETTING_: String::new(),
            _DISPLAY_: String::new(),
            SETTING_NO_TITLE: String::new(),
            hashtable: None,
            midletDestroyed: false,
        }
    }
}
impl std::ops::Deref for AllBinaryMidlet {
    type Target = MIDlet;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryMidlet {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinaryMidletDyn: crate::javax::microedition::midlet::MIDlet::MIDletDyn + crate::javax::microedition::lcdui::CommandListener::CommandListener {
    fn as_AllBinaryMidlet(&self) -> &AllBinaryMidlet;
    fn as_AllBinaryMidlet_mut(&mut self) -> &mut AllBinaryMidlet;
    fn setDisplay(&mut self, mut newDisplay: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) { AllBinaryMidlet::setDisplay(self.as_AllBinaryMidlet_mut(), newDisplay) }
    fn getDisplay(&mut self) -> Option<Rc<RefCell<Display>>> { AllBinaryMidlet::getDisplay(self.as_AllBinaryMidlet_mut()) }
    fn getCurrentDisplayable(&mut self) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>> { AllBinaryMidlet::getCurrentDisplayable(self.as_AllBinaryMidlet_mut()) }
    fn setDestroyed(&mut self, mut destroyed: bool) { AllBinaryMidlet::setDestroyed(self.as_AllBinaryMidlet_mut(), destroyed) }
    fn isDestroyed(&mut self) -> bool { AllBinaryMidlet::isDestroyed(self.as_AllBinaryMidlet_mut()) }
    fn destroyAppInRunnable(&mut self, mut unconditional: bool, mut isProgress: bool) { AllBinaryMidlet::destroyAppInRunnable(self.as_AllBinaryMidlet_mut(), unconditional, isProgress) }
    fn setStartStateHashtable(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>) { AllBinaryMidlet::setStartStateHashtable(self.as_AllBinaryMidlet_mut(), hashtable) }
    fn getStartStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { AllBinaryMidlet::getStartStateHashtable(self.as_AllBinaryMidlet_mut()) }
    fn getCurrentStateHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { AllBinaryMidlet::getCurrentStateHashtable(self.as_AllBinaryMidlet_mut()) }
}
impl AllBinaryMidletDyn for AllBinaryMidlet {
    fn as_AllBinaryMidlet(&self) -> &AllBinaryMidlet { self }
    fn as_AllBinaryMidlet_mut(&mut self) -> &mut AllBinaryMidlet { self }
}

impl crate::javax::microedition::midlet::MIDlet::MIDletDyn for AllBinaryMidlet {
    fn as_MIDlet(&self) -> &crate::javax::microedition::midlet::MIDlet::MIDlet { &self.base }
    fn as_MIDlet_mut(&mut self) -> &mut crate::javax::microedition::midlet::MIDlet::MIDlet { &mut self.base }
    fn startApp(&mut self) { Self::startApp(self) }
    fn pauseApp(&mut self) { Self::pauseApp(self) }
    fn destroyApp(&mut self, mut unconditional: bool) { Self::destroyApp(self, unconditional) }
}


