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
// package org.allbinary.graphics.canvas.transition.progress
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::transition::TransistionTypes::TransistionTypes;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::android::app::Activity::Activity;
use crate::java::lang::Exception::*;
use super::ProgressRunnable::ProgressRunnable;
use super::ProgressCanvas::ProgressCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ShowTitleProgressBarRunnable {
    pub base: ProgressRunnable,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub FADE_IN_HALF: Vec<i32>,
}


impl ShowTitleProgressBarRunnable {
    

    pub fn new_struct(mut midletActivity: Option<Rc<RefCell<Activity>>>, mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>>) -> Self {
        let mut this = Self {
            base: ProgressRunnable::new_struct(midletActivity.clone(), progressCanvas.clone()),
            logUtil: None,
            FADE_IN_HALF: Vec::new(),
        };
        this.logUtil = LogUtil::getInstance();
        this.FADE_IN_HALF = vec![({ let java_field = jcall!(TransistionTypes::getInstance()).FADE_IN_TO_HALF_ALPHA.clone(); java_field }).clone(), ({ let java_field = jcall!(TransistionTypes::getInstance()).FADE_IN_FROM_HALF_ALPHA.clone(); java_field }).clone()];
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut midletActivity: Option<Rc<RefCell<Activity>>>, mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(midletActivity, progressCanvas))))
    }
    

    pub fn run(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.midletActivity).onShowProgress(false, self.FADE_IN_HALF.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
}
impl std::ops::Deref for ShowTitleProgressBarRunnable {
    type Target = ProgressRunnable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ShowTitleProgressBarRunnable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::canvas::transition::progress::ProgressRunnable::ProgressRunnableDyn for ShowTitleProgressBarRunnable {
    fn as_ProgressRunnable(&self) -> &crate::org::allbinary::graphics::canvas::transition::progress::ProgressRunnable::ProgressRunnable { &self }
    fn as_ProgressRunnable_mut(&mut self) -> &mut crate::org::allbinary::graphics::canvas::transition::progress::ProgressRunnable::ProgressRunnable { &mut self }
}
impl crate::org::allbinary::thread::ARunnable::ARunnableDyn for ShowTitleProgressBarRunnable {
    fn as_ARunnable(&self) -> &crate::org::allbinary::thread::ARunnable::ARunnable { &self }
    fn as_ARunnable_mut(&mut self) -> &mut crate::org::allbinary::thread::ARunnable::ARunnable { &mut self }
}
impl crate::Runnable for ShowTitleProgressBarRunnable {
    fn run(&mut self) { Self::run(self) }
}


