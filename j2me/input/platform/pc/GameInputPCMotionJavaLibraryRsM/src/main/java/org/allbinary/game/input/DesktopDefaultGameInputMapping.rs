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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::configuration::persistance::GamePersistanceStrings::GamePersistanceStrings;
use crate::org::allbinary::game::input::mapping::InputToGameKeyMapping::InputToGameKeyMapping;
use crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping;
use crate::org::allbinary::input::motion::button::BasicTouchInputFactory::BasicTouchInputFactory;
use crate::org::allbinary::input::motion::gesture::TouchMotionGestureFactory::TouchMotionGestureFactory;
use super::PCKeyFactory::PCKeyFactory;
use super::GameKeyFactory::GameKeyFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct DesktopDefaultGameInputMapping {
    pub base: PersistentInputMapping,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DesktopDefaultGameInputMapping
impl crate::java::lang::JavaCycles::JavaTrace for DesktopDefaultGameInputMapping {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl DesktopDefaultGameInputMapping {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: PersistentInputMapping::new_struct(({ let java_field = jcall!(GamePersistanceStrings::getInstance()).DEFAULT_INPUT_MAPPING_RECORD_ID.clone(); java_field }).clone()),
        };
        // super(...) is in the struct literal above
        let mut pcKeyFactory: Option<Rc<RefCell<PCKeyFactory>>> = PCKeyFactory::getInstance();
        let mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>> = this.getInputMapping();
        let mut gameKeyFactory: Option<Rc<RefCell<GameKeyFactory>>> = GameKeyFactory::getInstance();
        let mut touchMotionGestureFactory: Option<Rc<RefCell<TouchMotionGestureFactory>>> = TouchMotionGestureFactory::getInstance();
        let mut basicTouchInputFactory: Option<Rc<RefCell<BasicTouchInputFactory>>> = BasicTouchInputFactory::getInstance();
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).FIRE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).ENTER.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM1.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).FOUR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM1.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._P.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM1.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).p.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).DPAD_UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).DPAD_DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).DPAD_LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).DPAD_RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM7.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._Y.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM9.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._I.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._U.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._H.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._J.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._N.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM5.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._M.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM7.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).y.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM9.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).i.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).u.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).h.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).j.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).n.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM5.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).m.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM7.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._Q.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM9.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._E.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._W.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._A.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._D.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._S.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM5.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory)._X.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM7.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).q.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM9.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).e.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).w.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).a.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).d.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).s.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM5.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).x.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(touchMotionGestureFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(touchMotionGestureFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(touchMotionGestureFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(touchMotionGestureFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).LEFT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).RIGHT.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM0.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).SPECIAL_BUTTON_FIVE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM7.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).SPECIAL_BUTTON_FOUR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM9.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).SPECIAL_BUTTON_THREE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM1.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).SPECIAL_BUTTON_TWO.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM3.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).SPECIAL_BUTTON_ONE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM2.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(basicTouchInputFactory).SPECIAL_BUTTON_SIX.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM3.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).THREE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM0.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).ZERO.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM0.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).ONE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_NUM0.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).SPACE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_POUND.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).DEL.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_POUND.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).TWO.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_STAR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).ESCAPE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).KEY_STAR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).STAR.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEVEL_DOWN.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).COMMA.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        jcall!(inputToGameKeyMapping).add(({ let java_field = jcall!(gameKeyFactory).LEVEL_UP.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>), ({ let java_field = jcall!(pcKeyFactory).PERIOD.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}
impl std::ops::Deref for DesktopDefaultGameInputMapping {
    type Target = PersistentInputMapping;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DesktopDefaultGameInputMapping {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn for DesktopDefaultGameInputMapping {
    fn as_PersistentInputMapping(&self) -> &crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &self.base }
    fn as_PersistentInputMapping_mut(&mut self) -> &mut crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &mut self.base }
}


