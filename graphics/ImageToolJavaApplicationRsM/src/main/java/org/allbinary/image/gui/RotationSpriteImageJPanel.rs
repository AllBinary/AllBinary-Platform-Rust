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
// package org.allbinary.image.gui
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::*;
// use crate::java::awt::image::BufferedImage::BufferedImage;
// use crate::java::awt::image::RenderedImage::RenderedImage;
use crate::java::io::File::File;
// use crate::javax::imageio::ImageIO::ImageIO;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::media::image::ImageJ2SERotationUtil::ImageJ2SERotationUtil;
use crate::org::allbinary::media::image::ImageProcessorInput::ImageProcessorInput;
use crate::org::allbinary::media::image::ImageProcessorInputCompositeInterface::ImageProcessorInputCompositeInterface;
use crate::org::allbinary::media::image::ImageStrings::ImageStrings;
use crate::org::allbinary::string::CommonPhoneStrings::CommonPhoneStrings;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::DefaultComboBoxModel::DefaultComboBoxModel;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JCheckBox::JCheckBox;
// use crate::javax::swing::JComboBox::JComboBox;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::JPanel::JPanel;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct RotationSpriteImageJPanel {
    pub base: JPanel,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub imageStrings: Option<Rc<RefCell<ImageStrings>>>,
    pub imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>,
    pub result: Option<Rc<RefCell<BufferedImage>>>,
    pub generateJButton: Option<Rc<RefCell<JButton>>>,
    pub jLabel1: Option<Rc<RefCell<JLabel>>>,
    pub jLabel2: Option<Rc<RefCell<JLabel>>>,
    pub jLabel3: Option<Rc<RefCell<JLabel>>>,
    pub jPanel1: Option<Rc<RefCell<JPanel>>>,
    pub jPanel2: Option<Rc<RefCell<JPanel>>>,
    pub jPanel3: Option<Rc<RefCell<JPanel>>>,
    pub totalAngleJComboBox: Option<Rc<RefCell<JComboBox>>>,
    pub totalFramesJComboBox: Option<Rc<RefCell<JComboBox>>>,
    pub writeOverOriginalJCheckBox: Option<Rc<RefCell<JCheckBox>>>,
}

impl ImageProcessorInputCompositeInterface for RotationSpriteImageJPanel {
    fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> { Self::getImageProcessorInput(self) }
    fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) { Self::setImageProcessorInput(self, imageProcessorInput) }
}

impl RotationSpriteImageJPanel {
    

    pub fn new_struct(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            logUtil: None,
            commonStrings: None,
            imageStrings: None,
            imageProcessorInput: None,
            result: None,
            generateJButton: None,
            jLabel1: None,
            jLabel2: None,
            jLabel3: None,
            jPanel1: None,
            jPanel2: None,
            jPanel3: None,
            totalAngleJComboBox: None,
            totalFramesJComboBox: None,
            writeOverOriginalJCheckBox: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.imageStrings = ImageStrings::getInstance();
        // super(...) is in the struct literal above
        this.initComponents();
        this.imageProcessorInput = imageProcessorInput.clone();
        this
    }

    pub fn new(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(imageProcessorInput))))
    }
    

    pub fn process(&mut self) {
        jcall!(RotationSpriteImageJPanelAnonymous4::new(self as *const Self as *mut Self, None)).start();
    }
    

    pub fn initComponents(&mut self) {
        self.jPanel1 = RotationSpriteImageJPanelAnonymous3::new(self as *const Self as *mut Self, None).map(|reference| Rc::new(RefCell::new(Rc::try_unwrap(reference).ok().expect("new object is not shared").into_inner().base)));
        self.jPanel2 = JPanel::new();
        self.totalFramesJComboBox = JComboBox::new();
        self.jLabel1 = JLabel::new();
        self.generateJButton = JButton::new();
        self.totalAngleJComboBox = JComboBox::new();
        self.jLabel3 = JLabel::new();
        self.writeOverOriginalJCheckBox = JCheckBox::new();
        self.jPanel3 = JPanel::new();
        self.jLabel2 = JLabel::new();
        let mut jPanel1Layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.jPanel1.clone());
        jcall!(self.jPanel1).setLayout(jPanel1Layout.clone());
        jcall!(jPanel1Layout).setHorizontalGroup(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(0, 436, i16::MAX.clone()));
        jcall!(jPanel1Layout).setVerticalGroup(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(0, 227, i16::MAX.clone()));
        { let java_receiver = self.totalFramesJComboBox.clone(); let java_arguments = (DefaultComboBoxModel::new(vec![({ let java_field = jcall!(CommonPhoneStrings::getInstance()).FOUR.clone(); java_field }).clone(), ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).NINE.clone(); java_field }).clone(), String::from("18"), String::from("20"), String::from("36")]),); jcall!(java_receiver).setModel(java_arguments.0); };
        jcall!(self.jLabel1).setText(String::from("Total Frames:"));
        jcall!(self.generateJButton).setText(String::from("Generate"));
        jcall!(self.generateJButton).addActionListener(RotationSpriteImageJPanelAnonymous2::new(self as *const Self as *mut Self, None));
        jcall!(self.totalAngleJComboBox).setModel(DefaultComboBoxModel::new(vec![String::from("360"), String::from("90")]));
        jcall!(self.totalAngleJComboBox).addActionListener(RotationSpriteImageJPanelAnonymous1::new(self as *const Self as *mut Self, None));
        jcall!(self.jLabel3).setText(String::from("Total Angle:"));
        jcall!(self.writeOverOriginalJCheckBox).setText(String::from("Write Over Original"));
        let mut jPanel2Layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.jPanel2.clone());
        jcall!(self.jPanel2).setLayout(jPanel2Layout.clone());
        jcall!(jPanel2Layout).setHorizontalGroup(jcall!(jcall!(jPanel2Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jPanel2Layout).createSequentialGroup()).add(8, 8, 8)).add(self.jLabel1.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.totalFramesJComboBox.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.jLabel3.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.totalAngleJComboBox.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.writeOverOriginalJCheckBox.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.generateJButton.clone())).addContainerGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())));
        jcall!(jPanel2Layout).setVerticalGroup(jcall!(jcall!(jPanel2Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jPanel2Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).BASELINE.clone(); java_field }).clone())).add(self.jLabel1.clone())).add(self.totalFramesJComboBox.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).add(self.generateJButton.clone())).add(self.totalAngleJComboBox.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).add(self.jLabel3.clone())).add(self.writeOverOriginalJCheckBox.clone())));
        jcall!(self.jLabel2).setText(String::from("Results:"));
        let mut jPanel3Layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.jPanel3.clone());
        jcall!(self.jPanel3).setLayout(jPanel3Layout.clone());
        jcall!(jPanel3Layout).setHorizontalGroup(jcall!(jcall!(jPanel3Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jPanel3Layout).createSequentialGroup()).add(self.jLabel2.clone())).addContainerGap(377, i16::MAX.clone())));
        jcall!(jPanel3Layout).setVerticalGroup(jcall!(jcall!(jPanel3Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(self.jLabel2.clone()));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(None /* Java this: a &mut self method has no Rc of itself */);
        self.setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone(), self.jPanel2.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())).add(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addContainerGap()).add(self.jPanel3.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())).addContainerGap())).add(self.jPanel1.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone()));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).add(self.jPanel2.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).UNRELATED.clone(); java_field }).clone())).add(self.jPanel3.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.jPanel1.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())));
    }
    

    pub fn generateJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.process();
    }
    

    pub fn totalAngleJComboBoxActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
    }
    

    pub fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> {
        return self.imageProcessorInput.clone();
    }
    

    pub fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) {
        self.imageProcessorInput = imageProcessorInput.clone();
    }
}
impl std::ops::Deref for RotationSpriteImageJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RotationSpriteImageJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct RotationSpriteImageJPanelAnonymous1 {
    pub base: ActionListener,
    pub jouter: *mut RotationSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>,
}


impl RotationSpriteImageJPanelAnonymous1 {

    pub fn new_struct(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).totalAngleJComboBoxActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for RotationSpriteImageJPanelAnonymous1 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RotationSpriteImageJPanelAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct RotationSpriteImageJPanelAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut RotationSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>,
}


impl RotationSpriteImageJPanelAnonymous2 {

    pub fn new_struct(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).generateJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for RotationSpriteImageJPanelAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RotationSpriteImageJPanelAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct RotationSpriteImageJPanelAnonymous3 {
    pub base: JPanel,
    pub jouter: *mut RotationSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>,
}


impl RotationSpriteImageJPanelAnonymous3 {

    pub fn new_struct(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
            if (unsafe { &mut *self.jouter }).result.is_some() {
                jcall!(graphics).as_Graphics_mut().drawImage((unsafe { &mut *self.jouter }).result.clone(), 0, 0, jcall!((unsafe { &mut *self.jouter }).result).getWidth(None), jcall!((unsafe { &mut *self.jouter }).result).getHeight(None), None);
            }
        }
}
impl std::ops::Deref for RotationSpriteImageJPanelAnonymous3 {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RotationSpriteImageJPanelAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct RotationSpriteImageJPanelAnonymous4 {
    pub base: Thread,
    pub jouter: *mut RotationSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>,
}

impl crate::Runnable for RotationSpriteImageJPanelAnonymous4 {
    fn run(&mut self) { Self::run(self) }
}

impl RotationSpriteImageJPanelAnonymous4 {

    pub fn new_struct(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: Thread::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut RotationSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<RotationSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        crate::java::lang::Thread::Thread::subclass(Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone())))))
    }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut generatedBufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = Vec::new();
                let mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>> = (unsafe { &mut *self.jouter }).getImageProcessorInput();
                let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(imageProcessorInput).getBufferedImageArray();
                for index in (0..(bufferedImageArray.len() as i32)) {
                    let mut totalFrames: Option<i32> = Some(((jcall!((unsafe { &mut *self.jouter }).totalFramesJComboBox).getSelectedItem()).clone() /* as String */).trim().parse::<i32>().expect("NumberFormatException"));
                    let mut totalAngle: Option<i32> = Some(((jcall!((unsafe { &mut *self.jouter }).totalAngleJComboBox).getSelectedItem()).clone() /* as String */).trim().parse::<i32>().expect("NumberFormatException"));
                    generatedBufferedImageArray = { let java_value = (jcall!(ImageJ2SERotationUtil::getInstance()).getRotatedImages(bufferedImageArray[(index) as usize].clone(), totalFrames.clone(), totalAngle.clone())).clone(); java_value };
                    (unsafe { &mut *self.jouter }).result = { let java_value = (jcall!(ImageJ2SERotationUtil::getInstance()).createSpriteImage(generatedBufferedImageArray.clone())).clone(); java_value };
                    jcall!((unsafe { &mut *self.jouter }).getParent()).repaint();
                    let mut file: Option<Rc<RefCell<File>>> = jcall!(imageProcessorInput).getFiles()[(index) as usize].clone();
                    if !jcall!((unsafe { &mut *self.jouter }).writeOverOriginalJCheckBox).isSelected() {
                        let mut filePath: String = jcall!(file).getAbsolutePath();
                        let mut extensionIndex: i32 = filePath.find(&({ let java_field = jcall!((unsafe { &mut *self.jouter }).imageStrings).PNG_EXTENSION.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1);
                        filePath = { let java_value = (jcall!(StringMaker::new()).append(filePath[(0) as usize..(extensionIndex) as usize].to_string()).append(({ let java_field = jcall!(CommonSeps::getInstance()).UNDERSCORE.clone(); java_field }).clone()).append(String::from("sprite")).append(({ let java_field = jcall!((unsafe { &mut *self.jouter }).imageStrings).PNG_EXTENSION.clone(); java_field }).clone()).toString()).clone(); java_value };
                        jcall!(logUtil).putF(format!("{}{}", String::from("New File Path: "), filePath), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone());
                        file = File::new1(filePath.clone());
                    }
                    let mut isWritten: bool = ImageIO::write(((unsafe { &mut *self.jouter }).result).clone() /* as RenderedImage */, ({ let java_field = jcall!((unsafe { &mut *self.jouter }).imageStrings).PNG.clone(); java_field }).clone(), file.clone());
                    jcall!(logUtil).putF(format!("{}{}", format!("{}{}", format!("{}{}", String::from("File: "), { match (file).clone() { Some(java_reference) => java_reference.borrow_mut().toString(), None => String::from("null") } }), String::from(" Wrote: ")), isWritten), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone());
                }
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for RotationSpriteImageJPanelAnonymous4 {
    type Target = Thread;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RotationSpriteImageJPanelAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



